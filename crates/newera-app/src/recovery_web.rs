//! Confirmed browser snapshots and metadata available even after a WASM trap.
//!
//! The snapshot says where its project came from (the `?project=` address
//! it was opened from, a cloud project or a file) and whether that source
//! holds exactly this copy. `recovery_rules` reads both when the tab opens,
//! so an older copy at the address never replaces work kept here; and a
//! snapshot with work its source has not got is set aside before another
//! project's takes its place.
use std::cell::{Cell, RefCell};

use base64::Engine as _;
use newera_core::Document;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use wasm_bindgen::JsValue;

const KEY: &str = "newera-autosave";
/// Where a snapshot with unsaved work goes when another project's takes the
/// main place: `<ASIDE>-<ms since 1970>`, the newest [`KEPT_ASIDE`] of them.
const ASIDE: &str = "newera-autosave-previous";
/// How many set-aside snapshots are kept; the oldest goes first.
const KEPT_ASIDE: usize = 5;
const LIMIT: usize = 3 * 1024 * 1024;

/// Still version 1: the fields added since are optional, so an editor a
/// version behind (a cached page) still restores it.
#[derive(Serialize, Deserialize)]
pub(crate) struct Snapshot {
    version: u32,
    pub name: String,
    pub revision: u64,
    pub saved_at: f64,
    pub data: String,
    /// The address the project was opened from, if any.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source: Option<String>,
    /// Whether that source holds exactly this copy.
    #[serde(default)]
    pub confirmed: bool,
    /// When the source last changed as this copy last saw it (ms since
    /// 1970, the source's own clock): opened from it, or written to it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub base: Option<f64>,
}

thread_local! {
    /// Where the project open now came from.
    static SOURCE: RefCell<Option<String>> = const { RefCell::new(None) };
    /// The revision its source is known to hold exactly.
    static CLEAN: Cell<Option<u64>> = const { Cell::new(None) };
    /// When the source last changed, as this project last saw it.
    static BASE: Cell<Option<f64>> = const { Cell::new(None) };
    /// Which project is open: a new number each time one replaces another,
    /// so two projects from nowhere are still two projects.
    static GENERATION: Cell<u64> = const { Cell::new(0) };
    /// What the main place holds now: the project it belongs to (0: one of
    /// an earlier visit), and whether its source has it. `None` until it is
    /// read or written.
    static SLOT: Cell<Option<(u64, bool)>> = const { Cell::new(None) };
}

/// Another project is open now, from `source` (`None`: from nowhere, such as
/// a new one), and its revision `clean` is exactly what that source holds.
pub(crate) fn bind(source: Option<String>, clean: Option<u64>) {
    SOURCE.with(|s| *s.borrow_mut() = source);
    CLEAN.with(|c| c.set(clean));
    BASE.with(|b| b.set(None));
    GENERATION.with(|g| g.set(g.get() + 1));
}

/// Which project is open now; see `bind`.
pub(crate) fn generation() -> u64 {
    GENERATION.with(Cell::get)
}

/// The snapshot in the main place is the open project's own (it was just
/// restored from there), not another's to set aside.
pub(crate) fn adopt() {
    SLOT.with(|s| s.set(s.get().map(|(_, kept)| (generation(), kept))));
}

/// The source of the open project last changed at `at` (ms since 1970).
pub(crate) fn set_base(at: Option<f64>) {
    BASE.with(|b| b.set(at));
}

/// Where the project open now came from.
pub(crate) fn source() -> Option<String> {
    SOURCE.with(|s| s.borrow().clone())
}

/// Its source now holds `revision` exactly.
pub(crate) fn confirm(revision: u64) {
    CLEAN.with(|c| c.set(Some(revision)));
}

/// Whether its source holds `revision` exactly.
pub(crate) fn confirmed(revision: u64) -> bool {
    CLEAN.with(Cell::get) == Some(revision)
}

/// Moves the snapshot in the main place aside, where the next project's
/// does not replace it.
///
/// # Errors
/// When the browser refuses to keep it there too: then nothing may replace
/// it.
pub(crate) fn set_aside() -> Result<(), String> {
    let storage = storage()?;
    let Some(raw) = storage
        .get_item(KEY)
        .map_err(|_| "cannot read browser snapshot")?
    else {
        return Ok(());
    };
    // A place of its own each, so a second project set aside does not
    // replace the first; only the oldest beyond a few go.
    storage
        .set_item(&format!("{ASIDE}-{}", js_sys::Date::now()), &raw)
        .map_err(|_| "browser refused to keep the previous project aside".to_owned())?;
    let mut aside: Vec<String> = (0..storage.length().unwrap_or(0))
        .filter_map(|i| storage.key(i).ok().flatten())
        .filter(|key| key.starts_with(ASIDE))
        .collect();
    let stamp = |key: &String| {
        key.rsplit('-')
            .next()
            .and_then(|ms| ms.parse::<f64>().ok())
            .unwrap_or(0.0)
    };
    aside.sort_by(|a, b| stamp(a).total_cmp(&stamp(b)));
    let extra = aside.len().saturating_sub(KEPT_ASIDE);
    for key in &aside[..extra] {
        let _ = storage.remove_item(key);
    }
    SLOT.with(|s| s.set(None));
    Ok(())
}

fn storage() -> Result<web_sys::Storage, String> {
    web_sys::window()
        .ok_or("no browser window")?
        .local_storage()
        .map_err(|_| "browser storage unavailable")?
        .ok_or_else(|| "browser storage unavailable".into())
}

pub(crate) fn status() -> Value {
    web_sys::window()
        .and_then(|w| js_sys::Reflect::get(&w, &JsValue::from_str("neweraRecovery")).ok())
        .and_then(|v| js_sys::JSON::stringify(&v).ok())
        .and_then(|v| v.as_string())
        .and_then(|v| serde_json::from_str(&v).ok())
        .unwrap_or_else(|| json!({"state":"not_saved"}))
}

fn publish(value: &Value) {
    if let Some(w) = web_sys::window()
        && let Ok(value) = js_sys::JSON::parse(&value.to_string())
    {
        let _ = js_sys::Reflect::set(&w, &JsValue::from_str("neweraRecovery"), &value);
    }
}

pub(crate) fn failed(reason: &str, revision: Option<u64>) {
    let mut value = status();
    value["state"] = json!("failed");
    value["reason"] = json!(reason);
    value["attempted_revision"] = json!(revision);
    publish(&value);
}

pub(crate) fn restored(snapshot: &Snapshot, revision: u64) {
    publish(
        &json!({"state":"restored", "restored_from_revision":if snapshot.saved_at > 0.0 { Some(snapshot.revision) } else { None },
        "restored_from_saved_at":snapshot.saved_at, "legacy":snapshot.saved_at == 0.0, "current_revision":revision,
        "source":snapshot.source}),
    );
}

/// The project the address asked for opened over the tab's own copy; that
/// copy, when it held work nowhere else has, was set aside.
pub(crate) fn opened(source: &str, aside: Option<&Snapshot>, revision: u64) {
    publish(
        &json!({"state":"opened", "source":source, "current_revision":revision,
        "set_aside":aside.map(|s| json!({"revision":s.revision, "saved_at":s.saved_at, "name":s.name}))}),
    );
}

pub(crate) fn load() -> Result<Option<Snapshot>, String> {
    let Some(raw) = storage()?
        .get_item(KEY)
        .map_err(|_| "cannot read browser snapshot")?
    else {
        return Ok(None);
    };
    if raw.starts_with('{') {
        let snapshot: Snapshot =
            serde_json::from_str(&raw).map_err(|_| "invalid browser snapshot")?;
        if snapshot.version != 1 {
            return Err("unsupported browser snapshot version".into());
        }
        SLOT.with(|s| s.set(Some((0, snapshot.confirmed))));
        Ok(Some(snapshot))
    } else {
        let (name, data) = raw
            .split_once('\n')
            .ok_or("invalid legacy browser snapshot")?;
        SLOT.with(|s| s.set(Some((0, false))));
        Ok(Some(Snapshot {
            version: 1,
            name: name.into(),
            revision: 0,
            saved_at: 0.0,
            data: data.into(),
            source: None,
            confirmed: false,
            base: None,
        }))
    }
}

pub(crate) fn save(doc: &Document) -> Result<(), String> {
    store(doc, &newera_core::to_project_bytes(doc))
}

pub(crate) fn store(doc: &Document, bytes: &[u8]) -> Result<(), String> {
    let result: Result<(), String> = (|| {
        if bytes.len() > LIMIT {
            return Err("browser snapshot exceeds 3 MiB; download a project backup".into());
        }
        let snapshot = Snapshot {
            version: 1,
            name: format!("{}.newera", doc.home().name),
            revision: doc.revision(),
            saved_at: js_sys::Date::now(),
            data: base64::engine::general_purpose::STANDARD.encode(bytes),
            source: source(),
            confirmed: confirmed(doc.revision()),
            base: BASE.with(Cell::get),
        };
        // Work on another project that its source never got goes aside
        // before this one takes its place; if it cannot, this one waits.
        let displaced = SLOT.with(|s| {
            s.get()
                .is_some_and(|(project, kept)| !kept && project != generation())
        });
        if displaced {
            set_aside()?;
        }
        let encoded = serde_json::to_string(&snapshot).map_err(|e| e.to_string())?;
        // A single atomic write keeps metadata tied to the exact saved bytes.
        // Quota failure preserves the previous snapshot and never advances saved_revision.
        storage()?
            .set_item(KEY, &encoded)
            .map_err(|_| "browser refused snapshot (quota or storage disabled)".to_owned())?;
        SLOT.with(|s| s.set(Some((generation(), snapshot.confirmed))));
        let mut value = status();
        value["state"] = json!("saved");
        value["saved_revision"] = json!(snapshot.revision);
        value["saved_at"] = json!(snapshot.saved_at);
        value["bytes"] = json!(bytes.len());
        value["source"] = json!(snapshot.source);
        value["confirmed"] = json!(snapshot.confirmed);
        if let Some(o) = value.as_object_mut() {
            o.remove("reason");
            o.remove("attempted_revision");
        }
        publish(&value);
        Ok(())
    })();
    if let Err(reason) = &result {
        failed(reason, Some(doc.revision()));
    }
    result
}
