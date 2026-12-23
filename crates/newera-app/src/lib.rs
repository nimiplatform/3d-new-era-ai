//! Desktop editor for 3D New Era AI.
//!
//! Layout follows classic home design tools: catalog and home contents on the
//! left, the 2D floor plan on top and the native 3D view below it.

// std's clock panics in a browser: see clippy.toml.
#![cfg_attr(target_arch = "wasm32", warn(clippy::disallowed_methods))]

mod about;
mod ai;
#[cfg(target_arch = "wasm32")]
mod ai_web;
mod app;
mod arrange;
#[cfg_attr(target_arch = "wasm32", allow(dead_code, unused_imports))]
mod assistant;
#[cfg_attr(target_arch = "wasm32", allow(dead_code, unused_imports))]
mod assistant_chat;
#[cfg_attr(target_arch = "wasm32", allow(dead_code, unused_imports))]
mod assistant_keys;
#[cfg_attr(target_arch = "wasm32", allow(dead_code, unused_imports))]
mod assistant_run;
mod autosave;
mod brickwork;
mod cabinets;
mod camera_control;
#[cfg(target_arch = "wasm32")]
mod cloud_web;
mod cutlist;
mod dialogs;
mod doortrim;
mod drapes;
mod ergonomics;
mod estimate;
mod files;
mod furniture_list;
#[cfg(not(target_arch = "wasm32"))]
mod gpu;
#[cfg_attr(target_arch = "wasm32", allow(dead_code, unused_imports))]
mod hosted;
#[cfg_attr(target_arch = "wasm32", allow(dead_code, unused_imports))]
mod hosted_account;
mod i18n;
mod icon;
mod jobs;
#[cfg(not(target_arch = "wasm32"))]
mod library;
#[cfg(not(target_arch = "wasm32"))]
mod no_window;
mod painting;
mod panels;
mod photo;
mod pour;
mod preferences;
mod print;
#[cfg(any(test, target_arch = "wasm32"))]
mod recovery_rules;
#[cfg(target_arch = "wasm32")]
mod recovery_web;
mod render_job;
#[cfg(target_arch = "wasm32")]
pub mod render_web;
#[cfg(test)]
mod screens;
mod skirting;
mod stretch;
mod summary;
mod tabs;
mod theme;
mod tiling;
mod video;
mod view;
mod wallpaper;

use std::path::PathBuf;

use newera_core::SharedDocument;

/// Options for [`run`].
#[derive(Debug, Clone, Default)]
pub struct AppOptions {
    /// MCP endpoint shown in the status bar, if the server is running.
    pub mcp_url: Option<String>,
    /// Project to open at startup.
    pub open: Option<PathBuf>,
}

/// The name the window gives the desktop: the X11 class and the Wayland
/// `app_id`. The menu entry's `StartupWMClass` says the same, and so do the
/// Flatpak, the `AppStream` metadata and the .deb, .rpm and `AppImage` entries,
/// so the dock shows the app's own icon and groups its windows whichever way
/// it was installed.
pub const APP_ID: &str = "io.github.leandrodaf.newera";

/// Opens the editor window and blocks until it is closed.
#[cfg(not(target_arch = "wasm32"))]
pub fn run(document: SharedDocument, options: AppOptions) -> eframe::Result {
    let mut viewport = eframe::egui::ViewportBuilder::default()
        .with_title("3D New Era AI")
        .with_app_id(APP_ID)
        .with_inner_size([1440.0, 920.0])
        .with_min_inner_size([960.0, 620.0]);
    if let Some(icon) = app_icon() {
        viewport = viewport.with_icon(icon);
    }
    gpu::watch_panics();
    gpu::keep(&document);
    let step = gpu::launch();
    #[cfg_attr(not(target_os = "macos"), allow(unused_mut))]
    let mut wgpu_options = wgpu_options(step.backends);
    // A Mac whose GPU cannot build egui's pipeline is told so in a dialog
    // (`after_window`), rather than aborting where nothing can unwind.
    #[cfg(target_os = "macos")]
    {
        wgpu_options.wgpu_setup =
            gpu::checked_device(&wgpu_options.wgpu_setup).map_err(eframe::Error::Wgpu)?;
    }
    #[cfg_attr(not(target_os = "linux"), allow(unused_mut))]
    let mut native = eframe::NativeOptions {
        viewport,
        wgpu_options,
        persistence_path: settings_file(),
        ..Default::default()
    };
    #[cfg(target_os = "linux")]
    if step.x11 {
        native.event_loop_builder = Some(Box::new(|builder| {
            use winit::platform::x11::EventLoopBuilderExtX11 as _;
            builder.with_x11();
        }));
    }
    eframe::run_native(
        "3D New Era AI",
        native,
        Box::new(move |cc| {
            if let Some(state) = &cc.wgpu_render_state {
                gpu::watch_device(state);
            }
            let mut app = app::NewEraApp::new(cc, document, options.mcp_url);
            if std::env::var_os(gpu::REOPENED_LOST).is_some() {
                app.set_status(i18n::tr(
                    "A placa de vídeo parou e o editor foi reaberto. O que não estava salvo foi guardado.",
                ));
            }
            app.check_for_update(&cc.egui_ctx);
            if let Some(path) = options.open {
                app.open_path(&path);
            }
            Ok(Box::new(app))
        }),
    )
}

/// What happens once the editor window is gone, when it went because of
/// the GPU: the program opens itself again (on the next backend when the
/// window never opened, on the same one with the project offered back when
/// the GPU was lost), or, when there is nothing left to try, says why in a
/// system dialog. True when another program was started; the caller then
/// closes this one quietly. Call after the window's own threads (the MCP
/// server) have let go of what the next program needs.
#[cfg(not(target_arch = "wasm32"))]
pub fn after_window(result: &std::thread::Result<eframe::Result>) -> bool {
    // A panic that was the GPU's has marked it lost already; any other one
    // is a bug that opening again would only repeat.
    let failed_to_open = matches!(result, Ok(Err(eframe::Error::Wgpu(_))));
    if gpu::after_window(failed_to_open) {
        return true;
    }
    if let Ok(Err(err @ eframe::Error::Wgpu(_))) = result
        && !gpu::drew()
    {
        // The one report of a GPU no backend opened: eframe's own line for
        // each step it gave up on is a breadcrumb (see newera-telemetry).
        gpu::report_no_window(&err.to_string());
        no_window::explain_no_gpu(&err.to_string());
    }
    false
}

/// Where the settings live: language, theme, units, recent files. eframe would
/// otherwise derive the folder from [`APP_ID`], and every install from before
/// the window had an id would open with its settings gone; it stays the one
/// the app has always used.
#[cfg(not(target_arch = "wasm32"))]
fn settings_file() -> Option<PathBuf> {
    let dir = eframe::storage_dir("3D New Era AI")?;
    std::fs::create_dir_all(&dir).ok()?;
    Some(dir.join("app.ron"))
}

/// The default wgpu setup, minus the validation of indirect draws.
///
/// wgpu builds a compute pipeline for that check when the device is created,
/// and the Metal compiler of older Intel Macs (macOS 12) fails on it, which
/// loses the device and closes the editor at launch. Nothing here draws
/// indirectly, so the check guards nothing; `WGPU_VALIDATION_INDIRECT_CALL=1`
/// still turns it back on. The device also asks for the adapter's largest
/// buffer.
///
/// The device asks for no limit beyond what the adapter offers: egui asks
/// for 8192-pixel textures and wgpu's defaults for 16 values between shader
/// stages, and older GPUs (4096 and 15) refused the device outright, so the
/// window never opened. A window wider than the GPU's textures still opens.
///
/// Direct3D 12 compiles shaders with FXC, which every Windows has. wgpu
/// would otherwise take any `dxcompiler.dll` on the path, and an old one
/// another program put there answered `E_NOINTERFACE` and lost Direct3D 12
/// altogether. `WGPU_DX12_COMPILER` still chooses.
///
/// `backends`, when given, replaces wgpu's own list: see [`gpu`].
#[cfg(not(target_arch = "wasm32"))]
fn wgpu_options(backends: Option<eframe::wgpu::Backends>) -> eframe::egui_wgpu::WgpuConfiguration {
    use eframe::{egui_wgpu::WgpuSetup, wgpu::InstanceFlags};
    let mut options = eframe::egui_wgpu::WgpuConfiguration::default();
    if let WgpuSetup::CreateNew(setup) = &mut options.wgpu_setup {
        let flags = &mut setup.instance_descriptor.flags;
        *flags = flags
            .difference(InstanceFlags::VALIDATION_INDIRECT_CALL)
            .with_env();
        // The largest buffer this GPU takes rather than wgpu's portable
        // 256 MiB, so a big scene goes up in as few parts as it can.
        let base = std::sync::Arc::clone(&setup.device_descriptor);
        setup.device_descriptor = std::sync::Arc::new(move |adapter| {
            let mut descriptor = base(adapter);
            descriptor.required_limits = within(descriptor.required_limits, &adapter.limits());
            descriptor
        });
        setup
            .instance_descriptor
            .backend_options
            .dx12
            .shader_compiler = eframe::wgpu::Dx12Compiler::Fxc.with_env();
        if let Some(backends) = backends {
            setup.instance_descriptor.backends = backends;
        }
    }
    options
}

/// The limits to ask a device for: `wanted`, lowered to what the adapter
/// `offers`, and with its largest buffer.
#[cfg(not(target_arch = "wasm32"))]
fn within(wanted: eframe::wgpu::Limits, offers: &eframe::wgpu::Limits) -> eframe::wgpu::Limits {
    let mut limits = wanted.or_worse_values_from(offers);
    limits.max_buffer_size = limits.max_buffer_size.max(offers.max_buffer_size);
    limits
}

/// The app mark (`assets/icon.svg`), for the window, dock and taskbar.
#[cfg(not(target_arch = "wasm32"))]
fn app_icon() -> Option<std::sync::Arc<eframe::egui::IconData>> {
    let png = include_bytes!("../assets/icon-256.png");
    let image = image::load_from_memory(png).ok()?.into_rgba8();
    let (width, height) = image.dimensions();
    Some(std::sync::Arc::new(eframe::egui::IconData {
        rgba: image.into_raw(),
        width,
        height,
    }))
}

#[cfg(target_arch = "wasm32")]
thread_local! {
    static WEB_BRIDGE: std::cell::RefCell<Option<(SharedDocument, eframe::egui::Context)>> =
        const { std::cell::RefCell::new(None) };
}

#[cfg(target_arch = "wasm32")]
fn with_web_bridge<T>(
    f: impl FnOnce(&SharedDocument, &eframe::egui::Context) -> Result<T, String>,
) -> Result<T, String> {
    WEB_BRIDGE.with(|cell| {
        let borrow = cell.borrow();
        let (doc, ctx) = borrow
            .as_ref()
            .ok_or_else(|| "3D New Era AI editor is not initialized yet".to_owned())?;
        f(doc, ctx)
    })
}

/// Serializes the active browser editor project into canonical `.newera` bytes.
#[cfg(target_arch = "wasm32")]
pub fn web_export_project_bytes() -> Result<Vec<u8>, String> {
    with_web_bridge(|document, _ctx| {
        let doc = document.read();
        Ok(newera_core::to_project_bytes(&doc))
    })
}

/// Returns a structured JSON summary of the active browser editor project.
#[cfg(target_arch = "wasm32")]
pub fn web_project_summary() -> Result<String, String> {
    with_web_bridge(|document, _ctx| {
        let doc = document.read();
        let home = doc.home();
        let rooms: Vec<serde_json::Value> = home
            .rooms
            .iter()
            .map(|room| {
                serde_json::json!({
                    "id": room.id.to_string(),
                    "name": room.name,
                    "areaM2": (room.area() / 10_000.0 * 100.0).round() / 100.0,
                })
            })
            .collect();
        let furniture: Vec<serde_json::Value> = home
            .furniture
            .iter()
            .map(|item| {
                serde_json::json!({
                    "id": item.id.to_string(),
                    "name": item.name,
                    "catalog": item.catalog,
                    "x": item.position.x,
                    "y": item.position.y,
                    "width": item.width,
                    "depth": item.depth,
                    "height": item.height,
                    "isOpening": item.opening.is_some(),
                })
            })
            .collect();
        let total_area_m2: f64 = home.rooms.iter().map(|r| r.area() / 10_000.0).sum();
        let summary = serde_json::json!({
            "name": home.name,
            "revision": doc.revision(),
            "wallCount": home.walls.len(),
            "roomCount": home.rooms.len(),
            "furnitureCount": home.furniture.len(),
            "levelCount": home.levels.len().max(1),
            "totalAreaM2": (total_area_m2 * 100.0).round() / 100.0,
            "rooms": rooms,
            "furniture": furniture,
        });
        serde_json::to_string(&summary).map_err(|err| err.to_string())
    })
}

/// Loads a `.newera` or `.sh3d` file into the live browser editor document.
#[cfg(target_arch = "wasm32")]
pub fn web_load_project_bytes(name: &str, bytes: &[u8]) -> Result<String, String> {
    with_web_bridge(|document, ctx| {
        let assets = std::path::PathBuf::from("/memory").join(name);
        let previous_assets = document.read().asset_dir();
        if name.to_ascii_lowercase().ends_with(".sh3d") {
            let stem = name.rsplit_once('.').map_or(name, |(s, _)| s);
            let (imported, _files) =
                newera_sh3d::import_bytes(bytes, stem, &assets).map_err(|err| err.to_string())?;
            if let Some(previous) = &previous_assets
                && *previous != assets
            {
                newera_core::vfs::unmount(previous);
            }
            let mut doc = document.write();
            doc.load(imported.home);
            doc.set_path(None);
            doc.set_asset_dir(Some(assets));
            let _ = crate::recovery_web::save(&doc);
        } else {
            let (project, files) =
                newera_core::project_from_bytes(bytes).map_err(|err| err.to_string())?;
            if let Some(previous) = &previous_assets {
                newera_core::vfs::unmount(previous);
            }
            let bundled = !files.is_empty();
            newera_core::vfs::mount(&assets, files);
            let mut doc = document.write();
            project.load_into(&mut doc);
            doc.mark_saved(name);
            doc.set_asset_dir(bundled.then_some(assets));
            let _ = crate::recovery_web::save(&doc);
        }
        ctx.request_repaint();
        Ok(())
    })?;
    web_project_summary()
}

/// Runs an in-process `newera-agent` CAD tool against the live browser document.
#[cfg(target_arch = "wasm32")]
pub fn web_run_agent_tool(tool_name: &str, args_json: &str) -> Result<String, String> {
    with_web_bridge(|document, ctx| {
        let input: serde_json::Value = if args_json.trim().is_empty() {
            serde_json::json!({})
        } else {
            serde_json::from_str(args_json).map_err(|err| format!("Invalid tool args JSON: {err}"))?
        };
        let outcome = newera_agent::tools::run(document, tool_name, input);
        let revision = document.read().revision();
        if !outcome.is_error {
            let _ = crate::recovery_web::save(&document.read());
            ctx.request_repaint();
        }
        serde_json::to_string(&serde_json::json!({
            "ok": !outcome.is_error,
            "text": outcome.text(),
            "revision": revision,
        }))
        .map_err(|err| err.to_string())
    })
}

/// Returns the list of supported in-process CAD tool specifications as JSON.
#[cfg(target_arch = "wasm32")]
pub fn web_list_agent_tools() -> Result<String, String> {
    let specs: Vec<serde_json::Value> = newera_agent::tools::specs()
        .into_iter()
        .map(|spec| {
            serde_json::json!({
                "name": spec.name,
                "description": spec.description,
                "inputSchema": spec.input_schema,
            })
        })
        .collect();
    serde_json::to_string(&specs).map_err(|err| err.to_string())
}

/// Starts the editor in a browser canvas, optionally with a project
/// (`.newera` JSON or bundle bytes) already open.
///
/// # Errors
/// When the canvas can't get a graphics context.
#[cfg(target_arch = "wasm32")]
pub async fn start_web(
    canvas: web_sys::HtmlCanvasElement,
    project: Option<(String, Vec<u8>)>,
    asked: bool,
) -> Result<(), wasm_bindgen::JsValue> {
    let document = SharedDocument::default();
    eframe::WebRunner::new()
        .start(
            canvas,
            eframe::WebOptions::default(),
            Box::new(move |cc| {
                WEB_BRIDGE.with(|cell| {
                    *cell.borrow_mut() = Some((document.clone(), cc.egui_ctx.clone()));
                });
                if let Some(body) = web_sys::window()
                    .and_then(|w| w.document())
                    .and_then(|d| d.body())
                {
                    let backend = cc.wgpu_render_state.as_ref().map_or_else(
                        || "WebGL".to_owned(),
                        |state| format!("{:?}", state.adapter.get_info().backend),
                    );
                    let _ = body.set_attribute("data-editor-backend", &backend);
                }
                let mut app = app::NewEraApp::new(cc, document, None);
                wasm_bindgen_futures::spawn_local(fetch_bundled(cc.egui_ctx.clone()));
                // The demo home is what a first visit opens on; someone who
                // was already drawing here gets their own work back instead.
                // A project the address asked for (a link from their AI,
                // "open in the editor") opens over it — unless the work kept
                // here is newer than that project's copy: see
                // `recovery_rules`.
                let (source, updated_at) = if asked { asked_project() } else { (None, None) };
                app.open_at_start(project, source, updated_at);
                Ok(Box::new(app))
            }),
        )
        .await
}

/// The project the address asked for (`?project=`), as the page fetched
/// it: its address, and when its source last changed (`window.neweraProject`,
/// set by the page from the account's answer), if it said.
#[cfg(target_arch = "wasm32")]
fn asked_project() -> (Option<String>, Option<f64>) {
    let Some(window) = web_sys::window() else {
        return (None, None);
    };
    let source = window
        .location()
        .search()
        .ok()
        .and_then(|search| web_sys::UrlSearchParams::new_with_str(&search).ok())
        .and_then(|params| params.get("project"));
    let updated_at = js_sys::Reflect::get(&window, &"neweraProject".into())
        .ok()
        .and_then(|p| js_sys::Reflect::get(&p, &"updated".into()).ok())
        .and_then(|u| u.as_f64());
    (source, updated_at)
}

/// Fetches the finished products' files from beside the page and mounts
/// them where the native builds embed them; until they arrive those pieces
/// are drawn from their catalog shape. All of them or none: a model without
/// its textures is worse than the shape.
#[cfg(target_arch = "wasm32")]
async fn fetch_bundled(ctx: eframe::egui::Context) {
    use wasm_bindgen::JsCast;
    use wasm_bindgen_futures::JsFuture;
    let Some(window) = web_sys::window() else {
        return;
    };
    let mut files = Vec::new();
    for name in newera_catalog::bundled_files() {
        let url = format!("assets/seating/{name}");
        let fetched = async {
            let response: web_sys::Response = JsFuture::from(window.fetch_with_str(&url))
                .await?
                .dyn_into()?;
            if !response.ok() {
                return Err(wasm_bindgen::JsValue::from_str(&format!(
                    "HTTP {}",
                    response.status()
                )));
            }
            let buffer = JsFuture::from(response.array_buffer()?).await?;
            Ok(js_sys::Uint8Array::new(&buffer).to_vec())
        };
        match fetched.await {
            Ok(bytes) => files.push(((*name).to_owned(), bytes)),
            Err(e) => {
                web_sys::console::warn_1(&format!("{url} did not load: {e:?}").into());
                return;
            }
        }
    }
    newera_catalog::mount_bundled(files);
    ctx.request_repaint();
}

#[cfg(all(test, not(target_arch = "wasm32")))]
mod tests {
    use eframe::{egui_wgpu::WgpuSetup, wgpu::InstanceFlags};

    #[test]
    fn the_editor_does_not_validate_indirect_draws() {
        let WgpuSetup::CreateNew(setup) = super::wgpu_options(None).wgpu_setup else {
            panic!("the editor creates its own wgpu instance");
        };
        let flags = setup.instance_descriptor.flags;
        if std::env::var_os("WGPU_VALIDATION_INDIRECT_CALL").is_none() {
            assert!(!flags.contains(InstanceFlags::VALIDATION_INDIRECT_CALL));
        }
    }

    /// The limits two GPUs refused the window with (#219): 4096-pixel
    /// textures and 15 values between shader stages.
    #[test]
    fn the_device_asks_for_no_more_than_the_adapter_offers() {
        use eframe::wgpu::Limits;
        let offers = Limits {
            max_texture_dimension_2d: 4096,
            max_inter_stage_shader_variables: 15,
            max_buffer_size: 1 << 31,
            ..Limits::downlevel_defaults()
        };
        let wanted = Limits {
            max_texture_dimension_2d: 8192,
            ..Limits::default()
        };
        let asked = super::within(wanted.clone(), &offers);
        assert!(asked.check_limits(&offers), "{asked:?}");
        assert_eq!(asked.max_texture_dimension_2d, 4096);
        assert_eq!(asked.max_inter_stage_shader_variables, 15);
        assert_eq!(
            asked.max_buffer_size,
            1 << 31,
            "the adapter's largest buffer"
        );
        // A GPU that offers more is asked for what was wanted.
        let big = Limits {
            max_texture_dimension_2d: 16384,
            ..Limits::default()
        };
        assert_eq!(super::within(wanted, &big).max_texture_dimension_2d, 8192);
    }

    #[test]
    fn direct3d_compiles_with_the_compiler_windows_has() {
        let WgpuSetup::CreateNew(setup) = super::wgpu_options(None).wgpu_setup else {
            panic!("the editor creates its own wgpu instance");
        };
        if std::env::var_os("WGPU_DX12_COMPILER").is_none() {
            assert!(matches!(
                setup
                    .instance_descriptor
                    .backend_options
                    .dx12
                    .shader_compiler,
                eframe::wgpu::Dx12Compiler::Fxc
            ));
        }
    }

    #[test]
    fn a_fallback_backend_replaces_wgpus_list() {
        let WgpuSetup::CreateNew(setup) =
            super::wgpu_options(Some(eframe::wgpu::Backends::GL)).wgpu_setup
        else {
            panic!("the editor creates its own wgpu instance");
        };
        assert_eq!(
            setup.instance_descriptor.backends,
            eframe::wgpu::Backends::GL
        );
    }
}

#[cfg(test)]
mod desktop_identity {
    const ENTRY: &str = include_str!("../../../assets/linux/newera.desktop");
    const METAINFO: &str =
        include_str!("../../../assets/linux/io.github.leandrodaf.newera.metainfo.xml");

    /// The menu entry and the window name each other: with `StartupWMClass`
    /// left at the old window title, docks showed a generic icon for the
    /// running app and a second one for the launcher.
    #[test]
    fn the_menu_entry_names_the_window() {
        let class = ENTRY
            .lines()
            .find_map(|line| line.strip_prefix("StartupWMClass="))
            .expect("the menu entry has StartupWMClass");
        assert_eq!(class, super::APP_ID);
        assert!(METAINFO.contains(&format!("<id>{}</id>", super::APP_ID)));
        // Wayland finds the launcher by the window's id: the entry is
        // installed under it, and the metadata launches that file.
        let launchable = format!(
            "<launchable type=\"desktop-id\">{}.desktop</launchable>",
            super::APP_ID
        );
        assert!(METAINFO.contains(&launchable));
    }

    /// Settings stay in the folder they were always in, whatever the window's
    /// id: eframe would otherwise move them to one named after `APP_ID`.
    #[cfg(not(target_arch = "wasm32"))]
    #[test]
    fn settings_stay_where_they_were() {
        let file = super::settings_file().expect("a settings file");
        assert_eq!(file.file_name().and_then(|n| n.to_str()), Some("app.ron"));
        assert_eq!(
            file.parent(),
            eframe::storage_dir("3D New Era AI").as_deref()
        );
        assert_ne!(file.parent(), eframe::storage_dir(super::APP_ID).as_deref());
    }
}
