//! A graphics backend that kills the editor at launch is not tried again.
//!
//! Some drivers fail before the window has drawn anything: out of memory
//! while the device is created, a device lost while the first frame is
//! uploaded. The editor closes, the person opens it again, and it closes again
//! the same way — the same machine reported thirteen of those in eight
//! minutes. Nothing the person can do from inside the program, since there is
//! no program to do it in.
//!
//! So a launch leaves a note saying it started, and the note is cleared once
//! the window has drawn a few frames. A note still there at the next launch
//! means the last one died on the way, and that launch asks wgpu for the next
//! backend this system has (on Windows Vulkan, then OpenGL; on Linux OpenGL),
//! until one draws.
//!
//! On Windows the first launch opens on Direct3D 12, not on wgpu's choice:
//! wgpu picks Vulkan where both exist, and Intel's Vulkan driver crashes
//! inside `vkCreateDescriptorPool` while the device is made (`igvk64.dll`,
//! an access violation no Rust code can catch). The process dies before the
//! note can say anything, so the person met a crash on their very first
//! launch. Direct3D 12 is the system's own API and every Windows 10 GPU has
//! it; Vulkan stays as the next step. A new version of the program starts
//! from the default again, and so does a `WGPU_BACKEND` set by hand, which
//! always wins.
//!
//! The person need not open it again by hand, either: a launch that could
//! not open its window at all (no adapter for the backend, limits the GPU
//! does not reach) starts the program once more on the next backend, in the
//! same click, and only when every backend failed does it say so, in a
//! system dialog that names the GPU problem. On Linux the last step is
//! OpenGL through X11, where a Wayland session's OpenGL found no surface.
//!
//! A GPU that is lost later, with the window already drawing (a driver reset,
//! a device removed), does not change the backend: the window had drawn on
//! it, and the cause can be the scene as much as the driver. Its project is
//! copied where the autosaves go, the program opens again by itself, and that
//! copy is offered back. From the loss on the window draws nothing more and
//! closes, rather than handing egui a frame for a device that is gone. wgpu's
//! own errors (out of memory, validation) no longer close the window: they
//! are logged, the first of each kind reported, and the window keeps drawing
//! what it can.

use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::{Arc, Mutex, OnceLock};

use eframe::wgpu::Backends;
use newera_core::SharedDocument;
use serde::{Deserialize, Serialize};

/// Frames a launch has to draw before it counts as one that works.
const FRAMES_TO_TRUST: u32 = 3;

/// What the last launch left behind.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Note {
    /// The version that wrote it; another version starts over.
    pub(crate) version: String,
    /// How far along the backends of this system the launches went.
    pub(crate) step: usize,
    /// Set at launch, cleared once the window draws.
    pub(crate) starting: bool,
}

/// The operating systems with backends to fall back on.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum System {
    Windows,
    Linux,
    Other,
}

impl System {
    fn current() -> Self {
        if cfg!(target_os = "windows") {
            Self::Windows
        } else if cfg!(target_os = "linux") {
            Self::Linux
        } else {
            Self::Other
        }
    }

    /// The ways to open the window, in order; the first is wgpu's own
    /// choice.
    fn steps(self) -> &'static [Step] {
        const fn on(backends: Option<Backends>) -> Step {
            Step {
                backends,
                x11: false,
            }
        }
        // Not wgpu's choice, which is Vulkan where there is one: see the
        // module's notes on Intel's Vulkan driver.
        const WINDOWS: &[Step] = &[
            on(Some(Backends::DX12)),
            on(Some(Backends::VULKAN)),
            on(Some(Backends::GL)),
        ];
        const LINUX: &[Step] = &[
            on(None),
            on(Some(Backends::GL)),
            Step {
                backends: Some(Backends::GL),
                x11: true,
            },
        ];
        const OTHER: &[Step] = &[on(None)];
        match self {
            Self::Windows => WINDOWS,
            Self::Linux => LINUX,
            Self::Other => OTHER,
        }
    }
}

/// One way of opening the window.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Step {
    /// The backends wgpu may use; `None` leaves wgpu's choice.
    pub(crate) backends: Option<Backends>,
    /// The window through X11 even in a Wayland session.
    pub(crate) x11: bool,
}

impl Step {
    /// wgpu's choice, the way a launch with nothing to fall back from opens.
    pub(crate) const DEFAULT: Self = Self {
        backends: None,
        x11: false,
    };
}

/// The note for this launch, from the one the last launch left.
pub(crate) fn next(last: Option<Note>, version: &str, system: System) -> Note {
    let steps = system.steps().len();
    let step = match last {
        Some(last) if last.version == version && last.step < steps => {
            if last.starting {
                // Died before drawing: the next backend, and after the last
                // one the default again rather than none at all.
                (last.step + 1) % steps
            } else {
                last.step
            }
        }
        _ => 0,
    };
    Note {
        version: version.to_owned(),
        step,
        starting: true,
    }
}

/// The way of opening a note asks for.
pub(crate) fn step(note: &Note, system: System) -> Step {
    system
        .steps()
        .get(note.step)
        .copied()
        .unwrap_or(Step::DEFAULT)
}

/// The backends a note asks for; `None` leaves wgpu's choice.
#[cfg(test)]
pub(crate) fn backends(note: &Note, system: System) -> Option<Backends> {
    step(note, system).backends
}

/// Whether a panic message is the GPU giving up rather than the program.
pub(crate) fn is_gpu_panic(message: &str) -> bool {
    const SIGNS: [&str; 7] = [
        "Failed to create staging buffer",
        "Parent device is lost",
        "Device lost",
        "DeviceLost",
        "OutOfMemory",
        "HRESULT(0x80070008)",
        "HRESULT(0x887A0005)",
    ];
    SIGNS.iter().any(|sign| message.contains(sign))
}

static ARMED: AtomicBool = AtomicBool::new(false);
static FRAMES: AtomicU32 = AtomicU32::new(0);

fn note_path() -> Option<PathBuf> {
    eframe::storage_dir("3D New Era AI").map(|dir| dir.join("gpu-launch.json"))
}

fn write(note: &Note) {
    let Some(path) = note_path() else {
        return;
    };
    if let Some(dir) = path.parent() {
        let _ = std::fs::create_dir_all(dir);
    }
    if let Ok(json) = serde_json::to_string(note) {
        let _ = std::fs::write(path, json);
    }
}

/// Reads what the last launch left, writes this one's note and returns the
/// way to open the window. Call once, before the window opens.
pub(crate) fn launch() -> Step {
    if std::env::var_os("WGPU_BACKEND").is_some() {
        return Step::DEFAULT;
    }
    let system = System::current();
    let last = note_path()
        .and_then(|path| std::fs::read_to_string(path).ok())
        .and_then(|json| serde_json::from_str::<Note>(&json).ok());
    let retried = last.as_ref().is_some_and(|last| last.starting);
    let note = next(last, env!("CARGO_PKG_VERSION"), system);
    write(&note);
    ARMED.store(true, Ordering::Relaxed);
    let chosen = step(&note, system);
    if retried {
        tracing::warn!("the last launch closed before drawing; now opening with {chosen:?}");
    }
    newera_telemetry::set_tag("gpu.step", &note.step.to_string());
    chosen
}

/// Set once this process has reported why its window cannot open, so the
/// end of the window does not report the same failure again.
static SAID_WHY: AtomicBool = AtomicBool::new(false);

/// Reports, once per process, that no way of opening the window worked.
pub(crate) fn report_no_window(err: &str) {
    if !SAID_WHY.swap(true, Ordering::Relaxed) {
        tracing::error!("no graphics backend could open the window: {err}");
    }
}

/// Whether this process has drawn a frame.
pub(crate) fn drew() -> bool {
    FIRST_FRAME.get().is_some()
}

/// Counts a frame drawn; after a few, this launch works and its note is
/// cleared. Does nothing in a process that did not call [`launch`].
pub(crate) fn drew_frame() {
    FIRST_FRAME.get_or_init(std::time::Instant::now);
    if !ARMED.load(Ordering::Relaxed) {
        return;
    }
    if FRAMES.fetch_add(1, Ordering::Relaxed) == FRAMES_TO_TRUST - 1 {
        let Some(json) = note_path().and_then(|path| std::fs::read_to_string(path).ok()) else {
            return;
        };
        if let Ok(mut note) = serde_json::from_str::<Note>(&json) {
            note.starting = false;
            write(&note);
        }
    }
}

/// Set once the GPU device is lost, or a panic says it was: the window
/// cannot draw again, and the program opens again once it is closed.
static LOST: AtomicBool = AtomicBool::new(false);
/// Set by wgpu's out-of-memory error until the window has said so.
static OUT_OF_MEMORY: AtomicBool = AtomicBool::new(false);
/// The project of the window, for the copy made when its GPU is lost.
static DOCUMENT: OnceLock<SharedDocument> = OnceLock::new();
/// Whether that copy was made, so a loss and the panic after it make one.
static RESCUED: AtomicBool = AtomicBool::new(false);

/// Whether the GPU of this window was lost.
pub(crate) fn lost() -> bool {
    LOST.load(Ordering::Relaxed)
}

/// Set once wgpu says the window's device is lost: from then on a frame
/// draws nothing and the window closes (see [`stop_drawing`]).
static DEVICE_LOST: AtomicBool = AtomicBool::new(false);

/// Whether wgpu said the window's device is lost.
pub(crate) fn device_lost() -> bool {
    DEVICE_LOST.load(Ordering::Relaxed)
}

/// Whether wgpu ran out of memory since the last call.
pub(crate) fn ran_out_of_memory() -> bool {
    OUT_OF_MEMORY.swap(false, Ordering::Relaxed)
}

/// The window's project, for [`rescue`] to copy.
pub(crate) fn keep(document: &SharedDocument) {
    let _ = DOCUMENT.set(document.clone());
}

/// The GPU is gone: notes it and copies the unsaved project where the next
/// window offers it back. Once per process. The project's lock may be held
/// by the very frame that lost the device, so it is only waited on briefly.
fn rescue() {
    LOST.store(true, Ordering::Relaxed);
    newera_telemetry::set_tag("gpu_lost", "true");
    if RESCUED.swap(true, Ordering::Relaxed) {
        return;
    }
    keep_project();
}

/// Set once the project was copied after the loss, or had nothing unsaved.
static KEPT: AtomicBool = AtomicBool::new(false);

/// Held by whoever is copying the project after the loss.
static KEEPING: Mutex<()> = Mutex::new(());

/// Runs `copy` unless `kept` says a copy was made, one caller at a time:
/// the device-lost callback and the window's last frame can both try, and
/// two copies written at once in the same second share a file name. A
/// caller that waited for another one's copy finds it made and returns.
fn keep_once(kept: &AtomicBool, lock: &Mutex<()>, copy: impl FnOnce() -> bool) -> bool {
    if kept.load(Ordering::Acquire) {
        return true;
    }
    let _one = lock
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    if kept.load(Ordering::Acquire) {
        return true;
    }
    let done = copy();
    if done {
        kept.store(true, Ordering::Release);
    }
    done
}

/// Copies the project where the next window offers it back, unless that was
/// done already. True once it is kept.
fn keep_project() -> bool {
    keep_once(&KEPT, &KEEPING, || {
        let Some(document) = DOCUMENT.get() else {
            return true;
        };
        for _ in 0..50 {
            if let Some(doc) = document.try_read() {
                return match crate::autosave::rescue(&doc) {
                    Ok(Some(path)) => {
                        tracing::info!("project kept in {}", path.display());
                        true
                    }
                    Ok(None) => true,
                    Err(err) => {
                        tracing::warn!("project not kept after the GPU was lost: {err}");
                        false
                    }
                };
            }
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
        tracing::warn!("project not kept after the GPU was lost: it stayed locked");
        false
    })
}

/// Before the window closes on a lost GPU: the copy of the project once more
/// when the first try failed, which the frame that lost the device may have
/// caused by holding the project. A frame that draws nothing holds nothing.
/// A window that cannot draw cannot ask about unsaved changes either, so it
/// closes even when this fails; the failure is in the log.
pub(crate) fn keep_before_closing() {
    if !keep_project() {
        tracing::error!("the GPU was lost and the project could not be copied before closing");
    }
}

/// Marks a crash report as a lost GPU when it is one, and keeps the project.
/// Runs before the crash reporter's own panic hook.
pub(crate) fn watch_panics() {
    let previous = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        let payload = info.payload();
        let message = payload
            .downcast_ref::<&str>()
            .copied()
            .or_else(|| payload.downcast_ref::<String>().map(String::as_str))
            .unwrap_or_default();
        if is_gpu_panic(message) {
            rescue();
        }
        previous(info);
    }));
}

/// What to do with an error wgpu did not hand to anyone: by default wgpu
/// panics on every one, closing the window.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Uncaptured {
    /// Out of memory: the window warns and keeps drawing what it can.
    OutOfMemory,
    /// A use of an object the GPU had no memory left to make, after it ran
    /// out: the same shortage again, not a mistake of the editor's own.
    AfterOutOfMemory,
    /// A kind not seen yet in this process: reported once.
    Report,
    /// Seen already: logged only, so a mistake made every frame is not
    /// reported every frame.
    Repeat,
}

/// The uncaptured errors seen so far in this process.
#[derive(Debug, Default)]
pub(crate) struct Seen {
    /// The first line of each validation or internal error reported.
    kinds: std::collections::HashSet<String>,
    /// Whether the GPU ran out of memory.
    out_of_memory: bool,
}

/// How to take an uncaptured error, given the ones seen so far.
///
/// When the GPU runs out of memory, the object it was making (egui's font
/// atlas, a mesh's buffer) comes back invalid, and every later use of it is a
/// validation error naming that object: `Texture with 'egui_texid_Managed(0)'
/// label is invalid`. Those are the shortage already warned about, so they
/// are logged but not reported as a fault of their own.
pub(crate) fn uncaptured(error: &eframe::wgpu::Error, seen: &mut Seen) -> Uncaptured {
    match error {
        eframe::wgpu::Error::OutOfMemory { .. } => {
            seen.out_of_memory = true;
            Uncaptured::OutOfMemory
        }
        eframe::wgpu::Error::Validation { description, .. }
            if seen.out_of_memory && names_an_invalid_object(description) =>
        {
            Uncaptured::AfterOutOfMemory
        }
        eframe::wgpu::Error::Validation { description, .. }
        | eframe::wgpu::Error::Internal { description, .. } => {
            // The first line names the call; what follows carries the ids of
            // the objects, which differ every time.
            let kind = description.lines().next().unwrap_or_default().to_owned();
            if seen.kinds.insert(kind) {
                Uncaptured::Report
            } else {
                Uncaptured::Repeat
            }
        }
    }
}

/// Whether a validation error is about an object wgpu could not make, as
/// wgpu-core writes it: "Texture with 'label' label is invalid".
fn names_an_invalid_object(description: &str) -> bool {
    description
        .lines()
        .any(|line| line.trim_end().ends_with(" label is invalid"))
}

/// Keeps wgpu's errors on `device` from closing the window: by default wgpu
/// panics on every one.
fn handle_errors(device: &eframe::wgpu::Device) {
    let seen = Arc::new(Mutex::new(Seen::default()));
    device.on_uncaptured_error(Arc::new(move |error: eframe::wgpu::Error| {
        let mut seen = seen
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        match uncaptured(&error, &mut seen) {
            Uncaptured::OutOfMemory => {
                OUT_OF_MEMORY.store(true, Ordering::Relaxed);
                tracing::warn!("GPU out of memory: {error}");
            }
            Uncaptured::AfterOutOfMemory => {
                tracing::warn!("GPU object missing after running out of memory: {error}");
            }
            Uncaptured::Report => tracing::error!("wgpu error: {error}"),
            Uncaptured::Repeat => tracing::debug!("wgpu error again: {error}"),
        }
    }));
}

/// The device the window draws with, made here rather than by eframe, and
/// tried on egui's own pipeline before any window opens.
///
/// eframe makes its device and builds egui's pipeline on it in one step, so
/// an error there met wgpu's default handler, which panics. On a Mac that
/// panic happens where nothing can unwind, and the editor aborted at launch:
/// an old Intel Mac on macOS 15 has a Metal compiler that refuses the
/// language version wgpu asks for there (`metal3.2`). Here the device gets
/// the window's handler first, and a GPU that cannot build the pipeline is
/// said so, in a dialog, instead of closing the editor.
///
/// Only the Mac uses it: there is no other backend to fall back on, and its
/// one backend needs nothing from the window to pick a device. Elsewhere the
/// window's own fallbacks (see the top of this file) take care of it.
#[cfg_attr(not(target_os = "macos"), allow(dead_code))]
pub(crate) fn checked_device(
    setup: &eframe::egui_wgpu::WgpuSetup,
) -> Result<eframe::egui_wgpu::WgpuSetup, eframe::egui_wgpu::WgpuError> {
    use eframe::egui_wgpu::{RendererOptions, WgpuError, WgpuSetup, WgpuSetupExisting};
    use eframe::wgpu;
    let WgpuSetup::CreateNew(create) = setup else {
        return Ok(setup.clone());
    };
    pollster::block_on(async {
        let instance = setup.new_instance().await;
        let adapter = instance
            .request_adapter(&wgpu::RequestAdapterOptions {
                power_preference: create.power_preference,
                force_fallback_adapter: false,
                compatible_surface: None,
                apply_limit_buckets: false,
            })
            .await?;
        let (device, queue) = adapter
            .request_device(&(create.device_descriptor)(&adapter))
            .await?;
        handle_errors(&device);
        let validation = device.push_error_scope(wgpu::ErrorFilter::Validation);
        let internal = device.push_error_scope(wgpu::ErrorFilter::Internal);
        drop(eframe::egui_wgpu::Renderer::new(
            &device,
            wgpu::TextureFormat::Bgra8Unorm,
            RendererOptions::default(),
        ));
        let internal = internal.pop().await;
        let validation = validation.pop().await;
        if let Some(error) = internal.or(validation) {
            let detail = summary(&error.to_string());
            tracing::error!("the GPU cannot build the window's pipeline: {detail}");
            SAID_WHY.store(true, Ordering::Relaxed);
            return Err(WgpuError::CustomNativeAdapterSelectionError(detail));
        }
        Ok(WgpuSetup::Existing(WgpuSetupExisting {
            instance,
            adapter,
            device,
            queue,
        }))
    })
}

/// The part of a wgpu error a person can read in a dialog: its first lines,
/// without the shader compiler's notes on every version it would take.
pub(crate) fn summary(error: &str) -> String {
    error
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty() && !line.starts_with("note:"))
        .take(4)
        .collect::<Vec<_>>()
        .join(" ")
}

/// What is left of a frame once the GPU is lost: nothing to upload, and the
/// window closes. egui would otherwise upload the frame to the lost device,
/// fail to get a staging buffer for it, and panic; the program now opens
/// again by itself (see [`after_window`]) with the project offered back.
pub(crate) fn stop_drawing(output: &mut eframe::egui::FullOutput) {
    use eframe::egui::{ViewportCommand, ViewportId};
    output.shapes.clear();
    output.textures_delta = eframe::egui::TexturesDelta::default();
    if let Some(root) = output.viewport_output.get_mut(&ViewportId::ROOT)
        && !root.commands.contains(&ViewportCommand::Close)
    {
        root.commands.push(ViewportCommand::Close);
    }
}

/// Tags reports with the backend in use, keeps wgpu's errors from closing
/// the window, and keeps the project when the GPU device is lost.
pub(crate) fn watch_device(state: &eframe::egui_wgpu::RenderState) {
    let info = state.adapter.get_info();
    newera_telemetry::set_tag("gpu.backend", &format!("{:?}", info.backend));
    newera_telemetry::set_tag("gpu.device_type", &format!("{:?}", info.device_type));
    handle_errors(&state.device);
    state.device.set_device_lost_callback(|reason, message| {
        if reason == eframe::wgpu::DeviceLostReason::Destroyed {
            tracing::debug!("GPU device closed: {message}");
        } else {
            tracing::warn!("GPU device lost ({reason:?}): {message}");
            DEVICE_LOST.store(true, Ordering::Relaxed);
            rescue();
        }
    });
}

/// How many times in a row the program has opened itself again; set on the
/// program it opens.
const REOPENS: &str = "NEWERA_GPU_REOPENS";
/// Set on a program opened again because its GPU was lost.
pub(crate) const REOPENED_LOST: &str = "NEWERA_GPU_REOPENED";
/// The most times in a row the program opens itself again after a lost GPU,
/// so a device lost at every frame does not open windows forever.
const MOST_REOPENS_AFTER_LOSS: u32 = 2;

/// How long a window has to draw before a loss after it starts a new row
/// of reopens. A few frames are not enough: a GPU lost a second after every
/// launch would reopen the editor forever.
const ROW_BROKEN_AFTER: std::time::Duration = std::time::Duration::from_mins(1);

/// When this process drew its first frame.
static FIRST_FRAME: OnceLock<std::time::Instant> = OnceLock::new();

/// How many times this program was opened again in a row.
pub(crate) fn reopens() -> u32 {
    reopens_after(
        FIRST_FRAME.get().map(std::time::Instant::elapsed),
        std::env::var(REOPENS).ok().as_deref(),
    )
}

/// The row of reopens, for a window that has drawn for `drawn_for` (if at
/// all) and was opened with `value` in [`REOPENS`]. A window that drew for
/// [`ROW_BROKEN_AFTER`] broke the row.
fn reopens_after(drawn_for: Option<std::time::Duration>, value: Option<&str>) -> u32 {
    if drawn_for.is_some_and(|d| d >= ROW_BROKEN_AFTER) {
        return 0;
    }
    reopens_from(value)
}

fn reopens_from(value: Option<&str>) -> u32 {
    value.and_then(|v| v.trim().parse().ok()).unwrap_or(0)
}

/// Why the program opens itself again.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Reopen {
    /// The window never opened: the next way of opening it.
    NextStep,
    /// The GPU was lost: the same backend, with the project offered back.
    Lost,
}

/// Whether the program should open itself again, given how it ended.
/// `failed_to_open` is a window that never drew: no adapter, or a device
/// that could not be made.
pub(crate) fn should_reopen(
    lost: bool,
    failed_to_open: bool,
    reopens: u32,
    pinned: bool,
    system: System,
) -> Option<Reopen> {
    if lost && reopens < MOST_REOPENS_AFTER_LOSS {
        return Some(Reopen::Lost);
    }
    // The note moves one step per launch: past the last one there is
    // nothing new to try. A backend set by hand is not second-guessed.
    let steps = u32::try_from(system.steps().len()).unwrap_or(u32::MAX);
    (failed_to_open && !pinned && reopens + 1 < steps).then_some(Reopen::NextStep)
}

/// Opens this program again with the same arguments. True when it started.
// Not waited on: this program closes right after, and the one it opened is
// the editor from then on.
#[allow(clippy::zombie_processes)]
pub(crate) fn reopen(why: Reopen) -> bool {
    let Ok(exe) = std::env::current_exe() else {
        return false;
    };
    let mut command = std::process::Command::new(exe);
    command
        .args(std::env::args_os().skip(1))
        .env(REOPENS, (reopens() + 1).to_string());
    if why == Reopen::Lost {
        command.env(REOPENED_LOST, "1");
    } else {
        command.env_remove(REOPENED_LOST);
    }
    match command.spawn() {
        Ok(_) => {
            tracing::warn!("the editor opens again ({why:?})");
            true
        }
        Err(err) => {
            tracing::warn!("the editor could not open again: {err}");
            false
        }
    }
}

/// Decides, once the window is closed, whether the program opens itself
/// again. True when it did.
pub(crate) fn after_window(failed_to_open: bool) -> bool {
    let pinned = std::env::var_os("WGPU_BACKEND").is_some();
    let failed_to_open = failed_to_open && ARMED.load(Ordering::Relaxed) && !drew();
    match should_reopen(lost(), failed_to_open, reopens(), pinned, System::current()) {
        Some(why) => reopen(why),
        None => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn note(version: &str, step: usize, starting: bool) -> Note {
        Note {
            version: version.into(),
            step,
            starting,
        }
    }

    #[test]
    fn a_launch_that_died_before_drawing_moves_to_the_next_backend() {
        let first = next(None, "3.1.0", System::Windows);
        assert_eq!(first, note("3.1.0", 0, true));

        // Died at launch: Vulkan, then OpenGL.
        let second = next(Some(first), "3.1.0", System::Windows);
        assert_eq!(backends(&second, System::Windows), Some(Backends::VULKAN));
        let third = next(Some(second), "3.1.0", System::Windows);
        assert_eq!(backends(&third, System::Windows), Some(Backends::GL));
        // And after the last one, the first again.
        let fourth = next(Some(third), "3.1.0", System::Windows);
        assert_eq!(fourth.step, 0);
    }

    /// The first launch on Windows asked for wgpu's choice, which is Vulkan
    /// where a driver has it, and Intel's crashed inside the driver while
    /// the device was made (3D-NEW-ERA-AI-B4): it opens on Direct3D 12.
    #[test]
    fn windows_opens_on_direct3d_first() {
        let first = next(None, "3.12.0", System::Windows);
        assert_eq!(backends(&first, System::Windows), Some(Backends::DX12));
        assert!(
            System::Windows.steps().iter().all(|s| s.backends.is_some()),
            "no Windows step leaves the backend to wgpu's choice"
        );
    }

    #[test]
    fn a_launch_that_drew_keeps_its_backend_until_a_new_version() {
        let drew = note("3.1.0", 1, false);
        let again = next(Some(drew.clone()), "3.1.0", System::Windows);
        assert_eq!(again, note("3.1.0", 1, true));
        assert_eq!(backends(&again, System::Windows), Some(Backends::VULKAN));
        assert_eq!(next(Some(drew), "3.2.0", System::Windows).step, 0);
    }

    #[test]
    fn linux_falls_back_to_opengl_and_other_systems_stay() {
        let died = note("3.1.0", 0, true);
        let linux = next(Some(died.clone()), "3.1.0", System::Linux);
        assert_eq!(backends(&linux, System::Linux), Some(Backends::GL));
        let mac = next(Some(died), "3.1.0", System::Other);
        assert_eq!(backends(&mac, System::Other), None);
        // A note from a system with more steps does not index past these.
        let stale = next(Some(note("3.1.0", 3, true)), "3.1.0", System::Linux);
        assert_eq!(stale.step, 0);
    }

    #[test]
    fn linux_tries_x11_last() {
        let mut note = note("3.5.0", 0, true);
        for _ in 0..2 {
            note = next(Some(note), "3.5.0", System::Linux);
        }
        assert_eq!(
            step(&note, System::Linux),
            Step {
                backends: Some(Backends::GL),
                x11: true
            }
        );
        assert_eq!(next(Some(note), "3.5.0", System::Linux).step, 0);
    }

    /// A window that never opened opens again on each step this system has
    /// left, once each, and then stops to say why (#219).
    #[test]
    fn a_window_that_never_opened_tries_every_step_once() {
        let try_ = |reopens| should_reopen(false, true, reopens, false, System::Windows);
        assert_eq!(try_(0), Some(Reopen::NextStep));
        assert_eq!(try_(1), Some(Reopen::NextStep));
        assert_eq!(try_(2), None, "three steps: two reopens");
        let linux = |reopens| should_reopen(false, true, reopens, false, System::Linux);
        assert_eq!(linux(1), Some(Reopen::NextStep));
        assert_eq!(linux(2), None);
        assert_eq!(
            should_reopen(false, true, 0, false, System::Other),
            None,
            "nothing else to try on a Mac"
        );
        assert_eq!(
            should_reopen(false, true, 0, true, System::Windows),
            None,
            "WGPU_BACKEND set by hand"
        );
        assert_eq!(should_reopen(false, false, 0, false, System::Windows), None);
    }

    /// A lost GPU opens the editor again, but not forever (#218).
    #[test]
    fn a_lost_gpu_opens_the_editor_again_a_few_times() {
        assert_eq!(
            should_reopen(true, false, 0, false, System::Other),
            Some(Reopen::Lost)
        );
        assert_eq!(
            should_reopen(true, false, 1, true, System::Other),
            Some(Reopen::Lost)
        );
        assert_eq!(should_reopen(true, false, 2, false, System::Other), None);
        // A GPU lost a second after every launch stops after two reopens;
        // one lost after a minute of drawing starts a new row.
        let second = std::time::Duration::from_secs(1);
        assert_eq!(reopens_after(Some(second), Some("2")), 2);
        assert_eq!(reopens_after(None, Some("2")), 2);
        assert_eq!(reopens_after(Some(ROW_BROKEN_AFTER), Some("2")), 0);
        assert_eq!(reopens_from(None), 0);
        assert_eq!(reopens_from(Some("2")), 2);
        assert_eq!(reopens_from(Some("x")), 0);
    }

    /// wgpu's errors no longer close the window; the first of each kind is
    /// reported and its repeats only logged (#218).
    #[test]
    fn uncaptured_errors_are_reported_once_per_kind() {
        use eframe::wgpu::Error;
        let validation = |description: &str| Error::Validation {
            source: Box::new(std::io::Error::other("x")),
            description: description.to_owned(),
        };
        let mut seen = Seen::default();
        assert_eq!(
            uncaptured(&validation("In a draw command\n  buffer Id(1)"), &mut seen),
            Uncaptured::Report
        );
        assert_eq!(
            uncaptured(&validation("In a draw command\n  buffer Id(2)"), &mut seen),
            Uncaptured::Repeat
        );
        assert_eq!(
            uncaptured(&validation("In create_buffer"), &mut seen),
            Uncaptured::Report
        );
        let oom = Error::OutOfMemory {
            source: Box::new(std::io::Error::other("x")),
        };
        assert_eq!(uncaptured(&oom, &mut seen), Uncaptured::OutOfMemory);
    }

    /// After the GPU ran out of memory, the object it could not make is
    /// invalid and each use of it is a validation error. Those are the same
    /// shortage, not a new fault: an integrated AMD GPU on Windows reported
    /// `Texture with 'egui_texid_Managed(0)' label is invalid` a millisecond
    /// after running out (3D-NEW-ERA-AI-AY).
    #[test]
    fn an_object_missing_after_running_out_of_memory_is_not_reported() {
        use eframe::wgpu::Error;
        let validation = |description: &str| Error::Validation {
            source: Box::new(std::io::Error::other("x")),
            description: description.to_owned(),
        };
        let oom = Error::OutOfMemory {
            source: Box::new(std::io::Error::other("x")),
        };
        let invalid =
            "In Texture::create_view\n    Texture with 'egui_texid_Managed(0)' label is invalid\n";

        // Before any shortage, an invalid object is a mistake: reported.
        let mut seen = Seen::default();
        assert_eq!(
            uncaptured(&validation(invalid), &mut seen),
            Uncaptured::Report
        );

        let mut seen = Seen::default();
        assert_eq!(uncaptured(&oom, &mut seen), Uncaptured::OutOfMemory);
        assert_eq!(
            uncaptured(&validation(invalid), &mut seen),
            Uncaptured::AfterOutOfMemory
        );
        // Any other mistake after the shortage is still reported.
        assert_eq!(
            uncaptured(&validation("In a draw command\n  buffer Id(1)"), &mut seen),
            Uncaptured::Report
        );
    }

    /// The error an old Intel Mac on macOS 15 gave while egui built its
    /// pipeline, which aborted the editor at launch: the dialog says what
    /// failed, without the compiler's list of versions.
    #[test]
    fn a_pipeline_the_gpu_cannot_build_is_said_in_a_few_words() {
        let error = "Validation Error\n\nCaused by:\n  In Device::create_render_pipeline, label = 'egui_pipeline'\n    Internal error in ShaderStages(VERTEX) shader: Metal: error: invalid value 'metal3.2' in '-std=metal3.2'\nnote: use 'ios-metal1.0' for 'Metal 1.0 (iOS)' standard\nnote: use 'metal3.1' for 'Metal 3.1' standard\n\n\n";
        let said = summary(error);
        assert_eq!(
            said,
            "Validation Error Caused by: In Device::create_render_pipeline, label = 'egui_pipeline' Internal error in ShaderStages(VERTEX) shader: Metal: error: invalid value 'metal3.2' in '-std=metal3.2'"
        );
        assert!(!said.contains("note:"));
    }

    /// Once the GPU is lost, a frame uploads nothing and closes the window:
    /// egui panicked on the staging buffer of the frame after the loss.
    #[test]
    fn a_frame_after_the_gpu_is_lost_draws_nothing_and_closes() {
        use eframe::egui::{
            self, ViewportBuilder, ViewportClass, ViewportCommand, ViewportId, ViewportOutput,
        };
        let mut output = egui::FullOutput::default();
        output.shapes.push(egui::epaint::ClippedShape {
            clip_rect: egui::Rect::EVERYTHING,
            shape: egui::Shape::Noop,
            transform_after_tessellation: egui::emath::TSTransform::default(),
        });
        output.viewport_output.insert(
            ViewportId::ROOT,
            ViewportOutput {
                parent: ViewportId::ROOT,
                class: ViewportClass::Root,
                builder: ViewportBuilder::default(),
                viewport_ui_cb: None,
                commands: Vec::new(),
                repaint_delay: std::time::Duration::ZERO,
            },
        );
        stop_drawing(&mut output);
        stop_drawing(&mut output);
        assert!(output.shapes.is_empty());
        assert!(output.textures_delta.is_empty());
        assert_eq!(
            output.viewport_output[&ViewportId::ROOT].commands,
            vec![ViewportCommand::Close],
            "closed once, however many frames see the loss"
        );
    }

    /// The device-lost callback and the window's last frame both try to
    /// copy the project: one copy is written, never two at once, and a copy
    /// that failed is tried again.
    #[test]
    fn the_project_is_copied_once_whoever_asks() {
        use std::sync::atomic::AtomicU32;
        let kept = AtomicBool::new(false);
        let lock = Mutex::new(());
        let copies = AtomicU32::new(0);
        let writing = AtomicBool::new(false);
        std::thread::scope(|scope| {
            for _ in 0..8 {
                scope.spawn(|| {
                    assert!(keep_once(&kept, &lock, || {
                        assert!(!writing.swap(true, Ordering::SeqCst), "two writers at once");
                        std::thread::sleep(std::time::Duration::from_millis(20));
                        copies.fetch_add(1, Ordering::SeqCst);
                        writing.store(false, Ordering::SeqCst);
                        true
                    }));
                });
            }
        });
        assert_eq!(copies.load(Ordering::SeqCst), 1);

        let kept = AtomicBool::new(false);
        assert!(!keep_once(&kept, &lock, || false), "the first copy failed");
        assert!(keep_once(&kept, &lock, || true), "so the next one is made");
        assert!(keep_once(&kept, &lock, || unreachable!("kept already")));
    }

    #[test]
    fn gpu_panics_are_told_from_the_rest() {
        assert!(is_gpu_panic(
            "Failed to create staging buffer for index data. Index count: 117147."
        ));
        assert!(is_gpu_panic(
            "called `Result::unwrap()` on an `Err` value: Error { code: HRESULT(0x80070008), message: \"Not enough memory resources are available to process this command.\" }"
        ));
        assert!(!is_gpu_panic("min > max, or either was NaN"));
    }
}
