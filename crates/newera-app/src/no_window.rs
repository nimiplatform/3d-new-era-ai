//! What the program says once its window is gone, or before it ever
//! opened: no frame is running, so a system dialog may wait for its answer
//! here. Everywhere else a dialog goes through `files::ask`, since one that
//! waits inside a frame closes the editor on macOS; the test that checks so
//! leaves this file out, and nothing here may run while a window is open.

/// A system dialog saying the window could not open on this GPU, with
/// wgpu's own words and what to do about it.
pub(crate) fn explain_no_gpu(detail: &str) {
    if let Some(lang) = crate::i18n::Lang::from_system() {
        crate::i18n::set(lang);
    }
    let text = format!(
        "{}\n\n{}",
        crate::i18n::fill(
            "O editor não conseguiu usar a placa de vídeo deste computador: {}",
            &[&detail],
        ),
        crate::i18n::fill(
            "Atualize o driver de vídeo e abra de novo. Numa máquina virtual ou sem driver de vídeo, o editor no navegador funciona: {}",
            &[&"https://3dneweraai.com/app/"],
        ),
    );
    let _ = rfd::MessageDialog::new()
        .set_level(rfd::MessageLevel::Error)
        .set_title(crate::i18n::tr("Não foi possível abrir o editor"))
        .set_description(text)
        .set_buttons(rfd::MessageButtons::Ok)
        .show();
}
