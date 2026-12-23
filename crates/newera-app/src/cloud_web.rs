//! The tab's project kept in the account, as the service keeps it when no
//! tab is open.
//!
//! An AI that reaches the account while the editor is open and signed in
//! works in this tab, not on the service's copy. That copy was never
//! written: `file save` only started a download (which a browser may block
//! without a word) and answered "saved", and after hours of work a refresh
//! brought back the account's copy, hours old. Now a tab opened on one of
//! the account's projects (`?project=<service>/account/projects/<id>`)
//! writes it back after every change — the person's or the AI's — and
//! `file save` writes it now and answers once the service confirms, with the
//! revision the account reached. A tab on a project from nowhere keeps it in
//! the account as a new one when it is saved.
//!
//! One write at a time: changes made while one is on its way go in the next,
//! a moment later, as the project is then.

use std::cell::RefCell;

use newera_core::SharedDocument;
use serde_json::{Value, json};
use wasm_bindgen::JsCast;

/// How long after a write the next one may start, so a drag that changes
/// the project every frame is not a write every frame.
const GAP_MS: i32 = 1000;

/// How a write that never reached the account starts saying so.
const OFFLINE: &str = "the account could not be reached";
/// How a write the account failed on its side (a 5xx) starts saying so.
const SERVER: &str = "the account failed";

/// Whether a failed write is worth trying again by itself: the network, or
/// the service, not a refusal (signed out, no such project, no room).
fn retryable(why: &str) -> bool {
    why.starts_with(OFFLINE) || why.starts_with(SERVER)
}

#[derive(Debug, Default)]
struct Sync {
    /// A write is on its way.
    busy: bool,
    /// What the account said after the last write.
    cloud: Option<Value>,
    /// Why the last write failed, if it did.
    failure: Option<String>,
}

thread_local! {
    static SYNC: RefCell<Sync> = RefCell::default();
}

/// The account's service: the relay's own address.
fn service() -> String {
    crate::ai_web::relay_base()
}

/// The project the tab writes to, when it is one of the account's.
pub(crate) fn bound() -> Option<String> {
    let source = crate::recovery_web::source()?;
    source
        .starts_with(&format!("{}/account/projects/", service()))
        .then_some(source)
}

/// How the tab's project stands in the account, for the replies and the
/// window: `saved` (the account has this revision), `saving`, `unsaved`
/// (not yet, or the last write failed — `reason` says why) or `not_bound`
/// (the tab's project is not in the account).
pub(crate) fn status(document: &SharedDocument) -> Value {
    let revision = document.read().revision();
    SYNC.with(|s| {
        let s = s.borrow();
        let state = if bound().is_none() {
            "not_bound"
        } else if crate::recovery_web::confirmed(revision) {
            "saved"
        } else if s.busy {
            "saving"
        } else {
            "unsaved"
        };
        let mut value = json!({"state": state, "synced": state == "saved"});
        if let Some(cloud) = &s.cloud {
            value["cloud_revision"] = cloud["cloud_revision"].clone();
            value["updated"] = cloud["updated"].clone();
        }
        if let Some(why) = &s.failure {
            value["reason"] = json!(why);
        }
        value
    })
}

/// The project changed: writes it to the account, now or once the write on
/// its way is done. Nothing when the tab's project is not in the account.
pub(crate) fn nudge(document: &SharedDocument) {
    if bound().is_none() || SYNC.with(|s| s.borrow().busy) {
        return;
    }
    if crate::recovery_web::confirmed(document.read().revision()) {
        return;
    }
    SYNC.with(|s| s.borrow_mut().busy = true);
    let document = document.clone();
    wasm_bindgen_futures::spawn_local(async move {
        let _ = write(&document).await;
    });
}

/// Writes the project to the account now, waiting for a write already on
/// its way, and answers what the account said. A project from nowhere is
/// kept as a new one, named `name`, and the tab goes on writing to it.
///
/// # Errors
/// When there is no account to write to, or it refused.
pub(crate) async fn save_now(document: &SharedDocument, name: &str) -> Result<Value, String> {
    // One write at a time, whoever asks: a second one started while the
    // first is on its way could land after it with older bytes.
    let mut free = false;
    for _ in 0..600 {
        if !SYNC.with(|s| s.borrow().busy) {
            free = true;
            break;
        }
        sleep(100).await;
    }
    if !free {
        return Err(format!(
            "{OFFLINE} in a minute: a write is still on its way; save again in a moment"
        ));
    }
    SYNC.with(|s| s.borrow_mut().busy = true);
    if bound().is_none()
        && let Err(why) = create(document, name).await
    {
        SYNC.with(|s| s.borrow_mut().busy = false);
        return Err(why);
    }
    write(document).await
}

/// One write of the project as it is now, then the next if it changed
/// meanwhile.
async fn write(document: &SharedDocument) -> Result<Value, String> {
    let Some(url) = bound() else {
        SYNC.with(|s| s.borrow_mut().busy = false);
        return Err("the tab's project is not in the account".into());
    };
    SYNC.with(|s| s.borrow_mut().busy = true);
    let (revision, bytes) = {
        let doc = document.read();
        (doc.revision(), newera_core::to_project_bytes(&doc))
    };
    let answer = send("PUT", &url, &bytes).await;
    let outcome = match answer {
        Ok(mut said) => {
            // The revision of the bytes that went, which a change made while
            // they were on their way has already left behind.
            said["local_revision"] = serde_json::json!(revision);
            if crate::recovery_web::source().as_deref() == Some(url.as_str()) {
                crate::recovery_web::confirm(revision);
                crate::recovery_web::set_base(said["updated_ms"].as_f64());
                // The tab's own copy says so too, so a refresh knows the
                // account has it.
                let doc = document.read();
                if doc.revision() == revision {
                    let _ = crate::recovery_web::store(&doc, &bytes);
                }
            }
            SYNC.with(|s| {
                let mut s = s.borrow_mut();
                s.cloud = Some(said.clone());
                s.failure = None;
            });
            Ok(said)
        }
        Err(why) => {
            SYNC.with(|s| s.borrow_mut().failure = Some(why.clone()));
            Err(why)
        }
    };
    sleep(GAP_MS).await;
    SYNC.with(|s| s.borrow_mut().busy = false);
    // Changed while this one was on its way: the next write takes it. After
    // the network failed too — it comes back, and the work goes in then. An
    // account that refused is asked again on the next change, not before.
    let offline = matches!(&outcome, Err(why) if retryable(why));
    if offline {
        sleep(10_000).await;
    }
    if (outcome.is_ok() || offline) && !crate::recovery_web::confirmed(document.read().revision()) {
        nudge(document);
    }
    outcome
}

/// Keeps a project from nowhere in the account as a new one, and binds the
/// tab to it.
async fn create(document: &SharedDocument, name: &str) -> Result<(), String> {
    // The project this is for: if another replaces it while the account is
    // asked (`file new`), the account's new project is not that one's.
    let project = crate::recovery_web::generation();
    let bytes = newera_core::to_project_bytes(&document.read());
    let base = service();
    let url = web_sys::Url::new(&format!("{base}/account/projects"))
        .map_err(|_| "no account service".to_owned())?;
    url.search_params().set("name", name);
    let said = send("POST", &url.href(), &bytes).await?;
    let id = said["id"]
        .as_str()
        .ok_or("the account answered no project")?;
    if crate::recovery_web::generation() != project {
        return Err("another project was opened while this one was being kept; save again".into());
    }
    let source = format!("{base}/account/projects/{id}");
    crate::recovery_web::bind(Some(source), None);
    // Still the same project, now kept in the account: its snapshot is its
    // own, not one to set aside.
    crate::recovery_web::adopt();
    Ok(())
}

/// A request to the account with the person's cookie, carrying a project.
async fn send(method: &str, url: &str, bytes: &[u8]) -> Result<Value, String> {
    let options = web_sys::RequestInit::new();
    options.set_method(method);
    options.set_mode(web_sys::RequestMode::Cors);
    options.set_credentials(web_sys::RequestCredentials::Include);
    let body = js_sys::Uint8Array::from(bytes);
    options.set_body(&body);
    let headers = web_sys::Headers::new().map_err(|_| "no headers")?;
    let _ = headers.set("content-type", "application/octet-stream");
    options.set_headers(&headers);
    let request =
        web_sys::Request::new_with_str_and_init(url, &options).map_err(|_| "a bad address")?;
    let window = web_sys::window().ok_or("no window")?;
    let answer = wasm_bindgen_futures::JsFuture::from(window.fetch_with_request(&request))
        .await
        .map_err(|_| format!("{OFFLINE} (offline?)"))?;
    let response: web_sys::Response = answer.dyn_into().map_err(|_| "an odd answer")?;
    // The answer cut off on its way is the network failing, not the account.
    let text = wasm_bindgen_futures::JsFuture::from(
        response
            .text()
            .map_err(|_| format!("{OFFLINE} (no answer)"))?,
    )
    .await
    .map_err(|_| format!("{OFFLINE} (the answer was cut off)"))?
    .as_string()
    .unwrap_or_default();
    match response.status() {
        200 => serde_json::from_str(&text).map_err(|_| "the account answered something odd".into()),
        status @ 500..=599 => Err(format!("{SERVER} ({status}); trying again")),
        401 => Err("not signed in to the account in this browser".into()),
        404 => Err("the account has no such project (or this service keeps none)".into()),
        status => Err(format!("the account refused ({status}): {text}")),
    }
}

/// Waits `ms` milliseconds.
async fn sleep(ms: i32) {
    let promise = js_sys::Promise::new(&mut |resolve, _| {
        if let Some(window) = web_sys::window() {
            let _ = window.set_timeout_with_callback_and_timeout_and_arguments_0(&resolve, ms);
        }
    });
    let _ = wasm_bindgen_futures::JsFuture::from(promise).await;
}
