//! Drives an assistant session without freezing the window.
//!
//! On the desktop, on a thread that can wait on the network (`ureq`). In the
//! browser, in an async task of the page (`fetch`). Both step through the same
//! `newera-agent` session and the same provider translation; the window reads
//! what happened from [`Live`] every frame. At the end, everything the request
//! changed becomes a single undo step (A8).

use std::sync::{Arc, Mutex};

use eframe::egui;
use newera_agent::session::Next;
use newera_agent::{Budget, Event, Finish, Session, Wire};
use newera_core::SharedDocument;

/// What the running session has reported so far.
#[derive(Debug, Default)]
pub(crate) struct Live {
    /// Events not drawn yet.
    pub(crate) events: Vec<Event>,
    /// The session handed back, once it has finished.
    pub(crate) done: Option<Done>,
    /// The person asked it to stop.
    pub(crate) stop: bool,
}

/// A session that has finished.
#[derive(Debug)]
pub(crate) struct Done {
    pub(crate) finish: Finish,
    pub(crate) session: Session,
    /// The undo depth right after the request: if it drops below this, the
    /// person undid what the assistant did.
    pub(crate) undo_depth: usize,
    pub(crate) variant: usize,
}

pub(crate) type Shared = Arc<Mutex<Live>>;

fn lock(live: &Shared) -> std::sync::MutexGuard<'_, Live> {
    live.lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
}

/// Where the history stood when the request began.
fn begin(doc: &SharedDocument) -> (usize, usize) {
    let d = doc.read();
    (d.undo_depth(), d.active_variant())
}

/// Joins what the request changed into one undo step, unless the person
/// switched to another version of the project meanwhile, and returns the
/// resulting depth.
fn end(doc: &SharedDocument, depth: usize, variant: usize) -> usize {
    let mut d = doc.write();
    if d.active_variant() == variant {
        d.squash_since(depth);
    }
    d.undo_depth()
}

fn push(live: &Shared, ctx: &egui::Context, event: Event) {
    lock(live).events.push(event);
    ctx.request_repaint();
}

fn finish(live: &Shared, ctx: &egui::Context, done: Done) {
    lock(live).done = Some(done);
    ctx.request_repaint();
}

/// Starts the session and returns what to follow it through.
pub(crate) fn start(
    session: Session,
    wire: Box<dyn Wire + Send>,
    doc: SharedDocument,
    ctx: egui::Context,
    cap_usd: f64,
) -> Shared {
    let live: Shared = Arc::default();
    run(session, wire, doc, ctx, cap_usd, live.clone());
    live
}

#[cfg(not(target_arch = "wasm32"))]
fn run(
    mut session: Session,
    wire: Box<dyn Wire + Send>,
    doc: SharedDocument,
    ctx: egui::Context,
    cap_usd: f64,
    live: Shared,
) {
    use newera_agent::Provider as _;
    std::thread::spawn(move || {
        let mut provider = newera_agent::http::Http::new(wire);
        let (depth, variant) = begin(&doc);
        let mut budget = Budget::usd(cap_usd);
        // A tool that panics must not leave the panel "working" forever: the
        // session ends with an error and comes back.
        let outcome = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            loop {
                if lock(&live).stop {
                    break session.stop();
                }
                if let Next::Finished(f) = session.before_call(&budget) {
                    break f;
                }
                let reply = provider.send(&session.request());
                let next = match reply {
                    Err(error) => {
                        let (failed, added) = session.fail(&error);
                        // A lost answer may still have been billed: count the
                        // worst case.
                        budget.spent_micro += added;
                        Next::Finished(failed)
                    }
                    Ok(reply) => session.absorb(reply, &doc, &mut budget, &mut |e| {
                        push(&live, &ctx, e);
                    }),
                };
                if let Next::Finished(f) = next {
                    break f;
                }
            }
        }))
        .unwrap_or_else(|_| Finish::Error("the assistant failed internally".to_owned()));
        let undo_depth = end(&doc, depth, variant);
        finish(
            &live,
            &ctx,
            Done {
                finish: outcome,
                session,
                undo_depth,
                variant,
            },
        );
    });
}

#[cfg(target_arch = "wasm32")]
fn run(
    mut session: Session,
    wire: Box<dyn Wire + Send>,
    doc: SharedDocument,
    ctx: egui::Context,
    cap_usd: f64,
    live: Shared,
) {
    wasm_bindgen_futures::spawn_local(async move {
        let (depth, variant) = begin(&doc);
        let mut budget = Budget::usd(cap_usd);
        let outcome = loop {
            if lock(&live).stop {
                break session.stop();
            }
            if let Next::Finished(f) = session.before_call(&budget) {
                break f;
            }
            let request = wire.build(&session.request());
            let reply = match fetch(&request).await {
                Ok((status, body)) => wire.read(status, &body),
                Err(why) => Err(newera_agent::ProviderError {
                    kind: newera_agent::provider::ErrorKind::Transport,
                    message: why,
                }),
            };
            let next = match reply {
                Err(error) => {
                    let (failed, added) = session.fail(&error);
                    // A lost answer may still have been billed: count the worst case.
                    budget.spent_micro += added;
                    Next::Finished(failed)
                }
                Ok(reply) => {
                    // A photo or a 3D view path-traced here would hold the
                    // page's only thread for as long as it takes, and the tab
                    // (and the browser with it) would stop answering. They go
                    // to the render worker, the one the MCP already uses, and
                    // the session gets their answers ready.
                    // Only a reply that ends asking for its tools runs them,
                    // and then in the order asked: a view stored before a
                    // render of it is there when the render looks.
                    let calls: Vec<(String, String, serde_json::Value)> =
                        if reply.stop == newera_agent::Stop::ToolUse {
                            reply
                                .tool_uses()
                                .map(|(id, name, input)| {
                                    (id.to_owned(), name.to_owned(), input.clone())
                                })
                                .collect()
                        } else {
                            Vec::new()
                        };
                    let mut ready = std::collections::HashMap::new();
                    if calls.iter().any(|(_, name, _)| in_worker(name)) {
                        for (id, name, input) in calls {
                            let outcome = if in_worker(&name) {
                                match crate::render_web::mcp(
                                    &doc,
                                    &name,
                                    without_nulls(input),
                                    &ctx,
                                )
                                .await
                                {
                                    Ok(result) => newera_agent::tools::from_result(&result),
                                    Err(why) => newera_agent::tools::Outcome {
                                        content: vec![newera_agent::ResultPart::Text(why)],
                                        is_error: true,
                                    },
                                }
                            } else {
                                newera_agent::tools::run(&doc, &name, input)
                            };
                            ready.insert(id, outcome);
                        }
                    }
                    session.absorb_with(
                        reply,
                        &mut budget,
                        &mut |e| push(&live, &ctx, e),
                        &mut |id, name, input| {
                            ready
                                .remove(id)
                                .unwrap_or_else(|| newera_agent::tools::run(&doc, name, input))
                        },
                    )
                }
            };
            if let Next::Finished(f) = next {
                break f;
            }
        };
        let undo_depth = end(&doc, depth, variant);
        finish(
            &live,
            &ctx,
            Done {
                finish: outcome,
                session,
                undo_depth,
                variant,
            },
        );
    });
}

/// A call's arguments without the ones given as `null`: the tool reads those
/// as left out, the worker's bounds would read them as a value.
#[cfg_attr(not(target_arch = "wasm32"), allow(dead_code))]
fn without_nulls(mut input: serde_json::Value) -> serde_json::Value {
    if let Some(fields) = input.as_object_mut() {
        fields.retain(|_, v| !v.is_null());
    }
    input
}

/// Tools the browser runs in the render worker, never on the page's thread:
/// the ones that path-trace or rasterize the whole home.
#[cfg_attr(not(target_arch = "wasm32"), allow(dead_code))]
fn in_worker(name: &str) -> bool {
    newera_agent::tools::offered(name)
        && ["render_photo", "render_3d", "render_plan"].contains(&name)
}

/// Sends the provider's request through the page's `fetch` and returns the
/// status and body. A provider that refuses calls from pages (CORS) fails
/// here, at the network.
#[cfg(target_arch = "wasm32")]
async fn fetch(request: &newera_agent::HttpRequest) -> Result<(u16, String), String> {
    use wasm_bindgen::JsCast as _;
    let told = |e: wasm_bindgen::JsValue| e.as_string().unwrap_or_else(|| format!("{e:?}"));
    let options = web_sys::RequestInit::new();
    options.set_method("POST");
    options.set_mode(web_sys::RequestMode::Cors);
    let headers = web_sys::Headers::new().map_err(told)?;
    for (name, value) in &request.headers {
        headers.set(name, value).map_err(told)?;
    }
    options.set_headers(&headers);
    options.set_body(&wasm_bindgen::JsValue::from_str(&request.body));
    let call = web_sys::Request::new_with_str_and_init(&request.url, &options).map_err(told)?;
    let window = web_sys::window().ok_or("no window")?;
    let answer = wasm_bindgen_futures::JsFuture::from(window.fetch_with_request(&call))
        .await
        .map_err(|_| {
            crate::i18n::tr(
                "o provedor não respondeu a esta página (rede, ou ele não aceita chamadas do navegador)",
            )
            .to_owned()
        })?;
    let response = answer
        .dyn_into::<web_sys::Response>()
        .map_err(|_| "the provider answered something odd".to_owned())?;
    let text = wasm_bindgen_futures::JsFuture::from(response.text().map_err(told)?)
        .await
        .map_err(told)?
        .as_string()
        .unwrap_or_default();
    Ok((response.status(), text))
}

#[cfg(test)]
mod tests {
    /// The renders a browser hands to its worker; everything else runs as
    /// before.
    #[test]
    fn renders_go_to_the_worker() {
        assert!(super::in_worker("render_photo"));
        assert!(super::in_worker("render_3d"));
        assert!(!super::in_worker("home"));
        assert!(!super::in_worker("place"));
    }

    /// A dimension given as null is left out, as the tool itself reads it.
    #[test]
    fn nulls_are_left_out_for_the_worker() {
        let input = serde_json::json!({"w": null, "h": 300, "view": "aerial"});
        assert_eq!(
            super::without_nulls(input),
            serde_json::json!({"h": 300, "view": "aerial"})
        );
    }

    use newera_agent::script::{Script, reply};
    use newera_core::{Document, SharedDocument};
    use serde_json::json;

    use super::*;

    /// What one request changes comes back with a single Ctrl+Z, however many
    /// tools the assistant called.
    #[test]
    fn one_request_is_one_undo_step() {
        let doc = SharedDocument::new(Document::default());
        let (depth, variant) = begin(&doc);
        let mut session = Session::unpriced(
            newera_agent::Config::new("local-model", newera_agent::Effort::Low),
            &newera_agent::Prices::embedded(),
            "two bedrooms",
        );
        let mut provider = Script::from_api([
            reply::tool(
                "t1",
                "create",
                &json!({"walls": [{"pts": [[0, 0], [300, 0], [300, 300], [0, 300]], "closed": true}]}),
            ),
            reply::tool(
                "t2",
                "create",
                &json!({"walls": [{"pts": [[300, 0], [600, 0], [600, 300], [300, 300]], "closed": true}]}),
            ),
            reply::done("done"),
        ]);
        let finish = session.run(&mut provider, &doc, &mut Budget::usd(1.0), &mut |_| {});
        assert_eq!(finish, Finish::Done);
        assert!(doc.read().undo_depth() >= depth + 2, "two changes");
        let after = end(&doc, depth, variant);
        assert_eq!(after, depth + 1);
        doc.write().undo().unwrap();
        assert!(
            doc.read().home().walls.is_empty(),
            "one Ctrl+Z undoes it all"
        );
    }
}
