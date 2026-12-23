//! Browser entry point of the editor: `make web-editor` builds it into
//! `web/editor/`, where `index.html` calls [`start`].

#[cfg(target_arch = "wasm32")]
use wasm_bindgen::prelude::*;

/// Sends warnings and errors from the renderer (wgpu, eframe) to the browser
/// console, where they would otherwise be lost.
#[cfg(target_arch = "wasm32")]
struct ConsoleLog;

#[cfg(target_arch = "wasm32")]
impl log::Log for ConsoleLog {
    fn enabled(&self, metadata: &log::Metadata<'_>) -> bool {
        metadata.level() <= log::Level::Warn
    }

    fn log(&self, record: &log::Record<'_>) {
        if !self.enabled(record.metadata()) {
            return;
        }
        let text = JsValue::from_str(&format!("{}: {}", record.target(), record.args()));
        if record.level() == log::Level::Error {
            web_sys::console::error_1(&text);
        } else {
            web_sys::console::warn_1(&text);
        }
    }

    fn flush(&self) {}
}

/// A panic as the error report names it: what, then where.
///
/// In a browser a panic ends in a wasm `unreachable` trap, and that trap is
/// all the page's error handler saw (`RuntimeError: unreachable`), with the
/// panic's own words left in the console. The report now carries them.
pub fn panic_text(message: &str, location: Option<(&str, u32, u32)>) -> String {
    let message = message.trim();
    let message = if message.is_empty() {
        "panic with no message"
    } else {
        message
    };
    match location {
        Some((file, line, column)) => format!("{message} (at {file}:{line}:{column})"),
        None => message.to_owned(),
    }
}

/// Sends every panic to the console with its message and source location.
#[cfg(target_arch = "wasm32")]
fn report_panics() {
    std::panic::set_hook(Box::new(|info| {
        console_error_panic_hook::hook(info);
        let payload = info.payload();
        let message = payload
            .downcast_ref::<&str>()
            .copied()
            .or_else(|| payload.downcast_ref::<String>().map(String::as_str))
            .unwrap_or_default();
        let location = info.location().map(|l| (l.file(), l.line(), l.column()));
        web_sys::console::error_1(&JsValue::from_str(&panic_text(message, location)));
    }));
}

/// Starts the editor in the canvas with id `canvas_id`, opening `bytes`
/// (a `.newera` project named `name`) when given.
#[cfg(target_arch = "wasm32")]
#[wasm_bindgen]
pub async fn start(
    canvas_id: String,
    name: Option<String>,
    bytes: Option<Vec<u8>>,
    asked: Option<bool>,
) -> Result<(), JsValue> {
    use wasm_bindgen::JsCast;
    report_panics();
    if log::set_logger(&ConsoleLog).is_ok() {
        log::set_max_level(log::LevelFilter::Warn);
    }
    let canvas = web_sys::window()
        .and_then(|w| w.document())
        .and_then(|d| d.get_element_by_id(&canvas_id))
        .ok_or_else(|| JsValue::from_str("canvas not found"))?
        .dyn_into::<web_sys::HtmlCanvasElement>()?;
    let project = bytes.map(|b| (name.unwrap_or_else(|| "projeto.newera".into()), b));
    newera_app::start_web(canvas, project, asked.unwrap_or(false)).await
}

/// Runs a bounded render in an isolated worker, reporting progress by message.
#[cfg(target_arch = "wasm32")]
#[wasm_bindgen]
pub fn render_worker(request: &str, assets: &JsValue) -> Result<Vec<u8>, JsValue> {
    newera_app::render_web::render(request, assets).map_err(|e| JsValue::from_str(&e))
}

/// Exports the active browser CAD project into canonical `.newera` bytes.
#[cfg(target_arch = "wasm32")]
#[wasm_bindgen]
pub fn export_project_bytes() -> Result<Vec<u8>, JsValue> {
    newera_app::web_export_project_bytes().map_err(|e| JsValue::from_str(&e))
}

/// Loads a `.newera` or `.sh3d` file into the live browser CAD editor and returns its summary JSON.
#[cfg(target_arch = "wasm32")]
#[wasm_bindgen]
pub fn load_project_bytes(name: String, bytes: Vec<u8>) -> Result<String, JsValue> {
    newera_app::web_load_project_bytes(&name, &bytes).map_err(|e| JsValue::from_str(&e))
}

/// Returns a structured JSON summary of the live browser CAD project.
#[cfg(target_arch = "wasm32")]
#[wasm_bindgen]
pub fn get_project_summary() -> Result<String, JsValue> {
    newera_app::web_project_summary().map_err(|e| JsValue::from_str(&e))
}

/// Executes an in-process `newera-agent` CAD tool call against the live browser document.
#[cfg(target_arch = "wasm32")]
#[wasm_bindgen]
pub fn run_agent_tool(tool_name: String, args_json: String) -> Result<String, JsValue> {
    newera_app::web_run_agent_tool(&tool_name, &args_json).map_err(|e| JsValue::from_str(&e))
}

/// Lists the in-process `newera-agent` CAD tool specifications as JSON.
#[cfg(target_arch = "wasm32")]
#[wasm_bindgen]
pub fn list_agent_tools() -> Result<String, JsValue> {
    newera_app::web_list_agent_tools().map_err(|e| JsValue::from_str(&e))
}

#[cfg(test)]
mod tests {
    use super::panic_text;

    /// The panic that stopped the editor at /app/ when an AI called
    /// `sessions`: reported as "`RuntimeError`: unreachable", while what
    /// happened was only in the console.
    #[test]
    fn a_panic_is_reported_with_its_own_words_and_place() {
        assert_eq!(
            panic_text(
                "time not implemented on this platform",
                Some(("library/std/src/sys/time/unsupported.rs", 35, 9))
            ),
            "time not implemented on this platform (at library/std/src/sys/time/unsupported.rs:35:9)"
        );
        assert_eq!(panic_text("  boom\n", None), "boom");
        assert_eq!(panic_text("", None), "panic with no message");
    }
}
