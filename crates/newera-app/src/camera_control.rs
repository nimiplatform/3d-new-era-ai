//! Docked Camera Control side panel: live visitor positioning, storey
//! eye-level presets, lens sliders, compass nudges, and saved viewpoints.

use eframe::egui::{self, RichText, Vec2};
use newera_core::{Camera, Command, Level};

use crate::app::NewEraApp;
use crate::i18n::tr;
use crate::icon;
use crate::view::scene::Visitor;

/// Default standing eye height above a floor, cm.
const STANDING_EYE_CM: f64 = 165.0;
const SEATED_EYE_CM: f64 = 115.0;
const HIGH_EYE_CM: f64 = 220.0;
const STEP_WALK_CM: f64 = 35.0;
const STEP_Z_CM: f64 = 25.0;

/// UI state for the docked Camera Control side panel.
#[derive(Debug)]
pub(crate) struct CameraControlPanel {
    pub(crate) open: bool,
    pub(crate) eye_offset: f64,
    /// Elevation of the storey picked last, the base of the eye offset while
    /// the camera still stands at that storey's eye level.
    pub(crate) storey: Option<f64>,
    pub(crate) save_name: String,
    pub(crate) selected_stored: Option<usize>,
}

impl Default for CameraControlPanel {
    fn default() -> Self {
        Self {
            open: false,
            eye_offset: STANDING_EYE_CM,
            storey: None,
            save_name: String::new(),
            selected_stored: None,
        }
    }
}

/// Moves `cam` along its plan heading (`forward_cm`, `right_cm`) and vertically (`up_cm`).
pub(crate) fn walk_step(cam: &mut Camera, forward_cm: f64, right_cm: f64, up_cm: f64) {
    let (fx, fy) = cam.direction();
    let (rx, ry) = (-fy, fx);
    cam.x += fx * forward_cm + rx * right_cm;
    cam.y += fy * forward_cm + ry * right_cm;
    cam.z = (cam.z + up_cm).max(0.0);
}

/// Sets `cam.z` to `storey_elev_cm + eye_offset_cm` (clamped at or above ground).
pub(crate) fn apply_storey_eye_level(cam: &mut Camera, storey_elev_cm: f64, eye_offset_cm: f64) {
    cam.z = (storey_elev_cm + eye_offset_cm).max(0.0);
}

/// `yaw` (degrees) brought into `-180.0..180.0`: the same heading, so 270
/// and -90 read alike.
pub(crate) fn normalized_yaw(yaw: f64) -> f64 {
    (yaw + 180.0).rem_euclid(360.0) - 180.0
}

/// Maps `yaw` (degrees) to a human-readable compass direction in Newera's plan frame.
pub(crate) fn compass_label(yaw: f64) -> &'static str {
    let norm = normalized_yaw(yaw);
    if (-22.5..=22.5).contains(&norm) {
        "S (+y)"
    } else if norm > 22.5 && norm <= 67.5 {
        "SW"
    } else if norm > 67.5 && norm <= 112.5 {
        "W (-x)"
    } else if norm > 112.5 && norm <= 157.5 {
        "NW"
    } else if (-67.5..-22.5).contains(&norm) {
        "SE"
    } else if (-112.5..-67.5).contains(&norm) {
        "E (+x)"
    } else if (-157.5..-112.5).contains(&norm) {
        "NE"
    } else {
        "N (-y)"
    }
}

fn ensure_visitor<'a>(app: &'a mut NewEraApp, fallback: &Camera) -> &'a mut Camera {
    &mut app
        .scene
        .visitor
        .get_or_insert_with(|| Visitor {
            camera: fallback.clone(),
        })
        .camera
}

/// Draws the Camera Control panel when open: docked on the right in the wide
/// layout, a floating window over the single pane in the narrow one.
pub(crate) fn show(app: &mut NewEraApp, ui: &mut egui::Ui, narrow: bool) {
    if !app.camera_control.open {
        return;
    }

    let t = crate::theme::of(ui.visuals());
    if narrow {
        let ctx = ui.ctx().clone();
        let room = ctx.content_rect();
        egui::Window::new(tr("Controle de câmera"))
            .id(egui::Id::unique("camera_control_window"))
            .title_bar(false)
            .collapsible(false)
            .resizable(false)
            .anchor(egui::Align2::RIGHT_TOP, egui::vec2(-8.0, 72.0))
            .default_width((room.width() - 16.0).min(300.0))
            .max_height((room.height() - 180.0).max(200.0))
            .show(&ctx, |ui| contents(app, ui));
        return;
    }

    egui::Panel::right("camera_control")
        .resizable(true)
        .default_size(276.0)
        .min_size(240.0)
        .max_size(360.0)
        .frame(
            egui::Frame::new()
                .fill(t.surface)
                .inner_margin(egui::Margin::symmetric(10, 8)),
        )
        .show(ui, |ui| contents(app, ui));
}

fn contents(app: &mut NewEraApp, ui: &mut egui::Ui) {
    if header(ui) {
        app.set_camera_panel_open(false);
        return;
    }
    ui.separator();

    egui::ScrollArea::vertical()
        .id_salt("camera_control_scroll")
        .show(ui, |ui| {
            panel_body(app, ui);
        });
}

fn header(ui: &mut egui::Ui) -> bool {
    let t = crate::theme::of(ui.visuals());
    let mut close = false;
    ui.horizontal(|ui| {
        ui.label(RichText::new(icon::CAMERA).size(15.0).color(t.accent));
        ui.heading(tr("Controle de câmera"));
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            let close_resp = ui
                .add(egui::Button::new(RichText::new(icon::X).size(12.0)).frame(false))
                .on_hover_text(tr("Fechar"));
            // The glyph alone names nothing to a screen reader.
            close_resp
                .widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, tr("Fechar")));
            if close_resp.clicked() {
                close = true;
            }
        });
    });
    close
}

fn panel_body(app: &mut NewEraApp, ui: &mut egui::Ui) {
    let (levels, cameras) = {
        let doc = app.document.read();
        let home = doc.home();
        (home.levels.clone(), home.cameras.clone())
    };

    mode_section(app, ui, &cameras.observer);
    ui.add_space(6.0);
    ui.separator();

    storey_section(app, ui, &levels, &cameras.observer);
    ui.add_space(6.0);
    ui.separator();

    pose_section(app, ui, &cameras.observer);
    ui.add_space(6.0);
    ui.separator();

    saved_section(app, ui, &cameras);
}

fn mode_section(app: &mut NewEraApp, ui: &mut egui::Ui, observer: &Camera) {
    let visitor_on = app.scene.visitor.is_some();
    ui.horizontal(|ui| {
        if ui
            .selectable_label(
                visitor_on,
                format!("{} {}", icon::PERSON_SIMPLE_WALK, tr("Visitante")),
            )
            .clicked()
        {
            let _ = ensure_visitor(app, observer);
        }
        if ui
            .selectable_label(
                !visitor_on,
                format!("{} {}", icon::GLOBE, tr("Visão aérea")),
            )
            .clicked()
        {
            app.scene.visitor = None;
        }
    });
}

fn storey_section(app: &mut NewEraApp, ui: &mut egui::Ui, levels: &[Level], observer: &Camera) {
    let t = crate::theme::of(ui.visuals());
    ui.label(
        RichText::new(tr("Pavimento e altura do olho"))
            .strong()
            .color(t.ink),
    );
    ui.add_space(3.0);

    let current_z = app
        .scene
        .visitor
        .as_ref()
        .map_or(observer.z, |v| v.camera.z);
    let base = storey_base(&app.camera_control, levels, current_z);

    if levels.is_empty() {
        ui.weak(tr("Térreo único (0.00 m)"));
    } else {
        ui.horizontal_wrapped(|ui| {
            for level in levels {
                let active = (level.elevation - base).abs() < 1e-6;
                let label = format!("{} (+{:.2}m)", level.name, level.elevation / 100.0);
                if ui.selectable_label(active, label).clicked() {
                    let offset = app.camera_control.eye_offset;
                    app.camera_control.storey = Some(level.elevation);
                    let cam = ensure_visitor(app, observer);
                    apply_storey_eye_level(cam, level.elevation, offset);
                }
            }
        });
    }

    ui.add_space(4.0);
    ui.horizontal_wrapped(|ui| {
        for (label, offset) in [
            (tr("Sentado"), SEATED_EYE_CM),
            (tr("Em pé"), STANDING_EYE_CM),
            (tr("Alto"), HIGH_EYE_CM),
        ] {
            let active = (app.camera_control.eye_offset - offset).abs() < 1.0;
            if ui
                .selectable_label(active, format!("{label} {offset:.0} cm"))
                .clicked()
            {
                app.camera_control.eye_offset = offset;
                app.camera_control.storey = Some(base);
                let cam = ensure_visitor(app, observer);
                apply_storey_eye_level(cam, base, offset);
            }
        }
    });

    ui.add_space(2.0);
    let mut offset = app.camera_control.eye_offset;
    let resp = ui.add(
        egui::Slider::new(&mut offset, 20.0..=330.0)
            .step_by(5.0)
            .text(tr("Altura do olho"))
            .suffix(" cm"),
    );
    if resp.changed() {
        app.camera_control.eye_offset = offset;
        app.camera_control.storey = Some(base);
        let cam = ensure_visitor(app, observer);
        apply_storey_eye_level(cam, base, offset);
    }
}

/// The storey the eye offset stands on: the one picked last while the camera
/// still sits at its eye level, else the one under the camera's eye less the
/// offset — so consecutive offset edits keep their storey, and walking or
/// jumping the camera elsewhere picks the storey it reached.
fn storey_base(panel: &CameraControlPanel, levels: &[Level], z: f64) -> f64 {
    // A storey deleted or moved since it was picked no longer counts.
    if let Some(picked) = panel.storey
        && levels.iter().any(|lv| (lv.elevation - picked).abs() < 0.5)
        && (z - (picked + panel.eye_offset).max(0.0)).abs() < 1.0
    {
        return picked;
    }
    current_storey_elev(levels, z - panel.eye_offset)
}

fn current_storey_elev(levels: &[Level], z: f64) -> f64 {
    let mut chosen = 0.0;
    for lv in levels {
        if z >= lv.elevation - 5.0 {
            chosen = lv.elevation;
        }
    }
    chosen
}

fn pose_section(app: &mut NewEraApp, ui: &mut egui::Ui, observer: &Camera) {
    let t = crate::theme::of(ui.visuals());
    ui.label(
        RichText::new(tr("Posição, elevação e lente"))
            .strong()
            .color(t.ink),
    );
    ui.add_space(3.0);

    let mut draft = app
        .scene
        .visitor
        .as_ref()
        .map_or_else(|| observer.clone(), |v| v.camera.clone());
    // Shown as the same heading within the slider's range; written back only
    // when the user edits something.
    draft.yaw = normalized_yaw(draft.yaw);
    let mut edited = false;

    edited |= ui
        .add(
            egui::Slider::new(&mut draft.x, -500.0..=1500.0)
                .step_by(5.0)
                .text("X")
                .suffix(" cm")
                .clamping(egui::SliderClamping::Edits),
        )
        .changed();
    edited |= ui
        .add(
            egui::Slider::new(&mut draft.y, -500.0..=1500.0)
                .step_by(5.0)
                .text("Y")
                .suffix(" cm")
                .clamping(egui::SliderClamping::Edits),
        )
        .changed();
    edited |= ui
        .add(
            egui::Slider::new(&mut draft.z, 0.0..=1200.0)
                .step_by(5.0)
                .text("Z")
                .suffix(" cm")
                .clamping(egui::SliderClamping::Edits),
        )
        .changed();
    let yaw_label = crate::i18n::fill("Direção ({})", &[&compass_label(draft.yaw)]);
    edited |= ui
        .add(
            egui::Slider::new(&mut draft.yaw, -180.0..=180.0)
                .step_by(1.0)
                .text(yaw_label)
                .suffix("°")
                .clamping(egui::SliderClamping::Edits),
        )
        .changed();
    edited |= ui
        .add(
            egui::Slider::new(&mut draft.pitch, -85.0..=85.0)
                .step_by(1.0)
                .text(tr("Inclinação"))
                .suffix("°")
                .clamping(egui::SliderClamping::Edits),
        )
        .changed();
    edited |= ui
        .add(
            egui::Slider::new(&mut draft.fov, 25.0..=120.0)
                .step_by(1.0)
                .text("FOV")
                .suffix("°")
                .clamping(egui::SliderClamping::Edits),
        )
        .changed();

    ui.add_space(4.0);
    ui.horizontal_wrapped(|ui| {
        for (label, yaw) in [("N", 180.0), ("E", -90.0), ("S", 0.0), ("W", 90.0)] {
            if ui.button(label).clicked() {
                draft.yaw = yaw;
                edited = true;
            }
        }
        if ui.button(tr("Nivelar (0°)")).clicked() {
            draft.pitch = 0.0;
            edited = true;
        }
    });

    ui.add_space(2.0);
    ui.horizontal_wrapped(|ui| {
        if ui.button(tr("Avançar")).clicked() {
            walk_step(&mut draft, STEP_WALK_CM, 0.0, 0.0);
            edited = true;
        }
        if ui.button(tr("Recuar")).clicked() {
            walk_step(&mut draft, -STEP_WALK_CM, 0.0, 0.0);
            edited = true;
        }
        if ui.button(tr("Esquerda")).clicked() {
            walk_step(&mut draft, 0.0, -STEP_WALK_CM, 0.0);
            edited = true;
        }
        if ui.button(tr("Direita")).clicked() {
            walk_step(&mut draft, 0.0, STEP_WALK_CM, 0.0);
            edited = true;
        }
        if ui
            .button(crate::i18n::fill("Subir {} cm", &[&STEP_Z_CM]))
            .clicked()
        {
            walk_step(&mut draft, 0.0, 0.0, STEP_Z_CM);
            edited = true;
        }
        if ui
            .button(crate::i18n::fill("Descer {} cm", &[&STEP_Z_CM]))
            .clicked()
        {
            walk_step(&mut draft, 0.0, 0.0, -STEP_Z_CM);
            edited = true;
        }
    });

    if edited {
        app.scene.visitor = Some(Visitor { camera: draft });
    }
}

fn saved_section(app: &mut NewEraApp, ui: &mut egui::Ui, cameras: &newera_core::Cameras) {
    let t = crate::theme::of(ui.visuals());
    ui.label(
        RichText::new(tr("Pontos de vista salvos"))
            .strong()
            .color(t.ink),
    );
    ui.add_space(3.0);

    // Saving reads the live visitor camera; the aerial view has none to read,
    // and storing the observer would also switch the window to visitor mode.
    let can_save = app.scene.visitor.is_some();
    let aerial_hint = tr("Passe para o modo visitante para salvar a câmera");
    let mut jump_to: Option<(usize, Camera)> = None;
    let mut overwrite_idx: Option<usize> = None;
    let mut delete_idx: Option<usize> = None;

    if cameras.stored.is_empty() {
        ui.weak(tr("Nenhum ponto de vista salvo"));
    } else {
        for (i, cam) in cameras.stored.iter().enumerate() {
            let name = cam
                .name
                .clone()
                .unwrap_or_else(|| crate::i18n::fill("Ponto de vista {}", &[&(i + 1)]));
            let selected = app.camera_control.selected_stored == Some(i);
            ui.horizontal(|ui| {
                let room = (ui.available_width() - 62.0).max(60.0);
                let btn = egui::Button::selectable(selected, &name).min_size(Vec2::new(room, 0.0));
                if ui.add_sized(Vec2::new(room, 22.0), btn).clicked() {
                    jump_to = Some((i, cam.clone()));
                }
                let update_resp = ui
                    .add_enabled(can_save, egui::Button::new(icon::FLOPPY_DISK).small())
                    .on_hover_text(tr("Atualizar o ponto de vista com a câmera atual"))
                    .on_disabled_hover_text(aerial_hint);
                update_resp.widget_info(|| {
                    egui::WidgetInfo::labeled(
                        egui::Role::Button,
                        can_save,
                        crate::i18n::fill("Atualizar {}", &[&name]),
                    )
                });
                if update_resp.clicked() {
                    overwrite_idx = Some(i);
                }
                let delete_resp = ui
                    .small_button(icon::TRASH)
                    .on_hover_text(tr("Excluir ponto de vista salvo"));
                delete_resp.widget_info(|| {
                    egui::WidgetInfo::labeled(
                        egui::Role::Button,
                        true,
                        crate::i18n::fill("Excluir {}", &[&name]),
                    )
                });
                if delete_resp.clicked() {
                    delete_idx = Some(i);
                }
            });
        }
    }

    ui.add_space(4.0);
    let mut save_new = false;
    ui.horizontal(|ui| {
        let field_w = (ui.available_width() - 96.0).max(80.0);
        ui.add_sized(
            Vec2::new(field_w, 22.0),
            egui::TextEdit::singleline(&mut app.camera_control.save_name)
                .hint_text(tr("Nome do ponto de vista…")),
        );
        let save_resp = ui
            .add_enabled(can_save, egui::Button::new(tr("Salvar")))
            .on_disabled_hover_text(aerial_hint);
        save_resp.widget_info(|| {
            egui::WidgetInfo::labeled(egui::Role::Button, can_save, tr("Salvar ponto de vista"))
        });
        if save_resp.clicked() {
            save_new = true;
        }
    });

    if let Some((i, cam)) = jump_to {
        app.camera_control.selected_stored = Some(i);
        app.scene.visitor = Some(Visitor { camera: cam });
    }

    let live = app.scene.visitor.as_ref().map(|v| v.camera.clone());
    if let Some(i) = overwrite_idx
        && i < cameras.stored.len()
        && let Some(live_cam) = live.as_ref()
    {
        let mut cam = live_cam.clone();
        cam.name.clone_from(&cameras.stored[i].name);
        let mut next = cameras.clone();
        next.observer = cam.clone();
        next.observer_active = true;
        next.stored[i] = cam;
        app.camera_control.selected_stored = Some(i);
        app.run(|doc| doc.execute(Command::SetCameras { cameras: next }));
    } else if let Some(i) = delete_idx
        && i < cameras.stored.len()
    {
        let mut next = cameras.clone();
        next.stored.remove(i);
        app.camera_control.selected_stored =
            selection_after_delete(app.camera_control.selected_stored, i);
        app.run(|doc| doc.execute(Command::SetCameras { cameras: next }));
    } else if save_new && let Some(live_cam) = live.as_ref() {
        let mut cam = live_cam.clone();
        let mut next = cameras.clone();
        let trimmed = app.camera_control.save_name.trim().to_owned();
        cam.name = Some(if trimmed.is_empty() {
            crate::i18n::fill("Ponto de vista {}", &[&(next.stored.len() + 1)])
        } else {
            trimmed
        });
        next.observer = cam.clone();
        next.observer_active = true;
        next.stored.push(cam);
        let idx = next.stored.len() - 1;
        app.camera_control.selected_stored = Some(idx);
        app.camera_control.save_name.clear();
        app.run(|doc| doc.execute(Command::SetCameras { cameras: next }));
    }
}

/// Which saved viewpoint stays selected once the one at `deleted` is gone:
/// the deleted one leaves none, a later one moves up by one, an earlier one
/// is untouched.
fn selection_after_delete(selected: Option<usize>, deleted: usize) -> Option<usize> {
    match selected {
        Some(s) if s == deleted => None,
        Some(s) if s > deleted => Some(s - 1),
        other => other,
    }
}

#[cfg(test)]
mod tests {
    use egui_kittest::Harness;
    use egui_kittest::kittest::Queryable;
    use newera_core::{Camera, Document, SharedDocument};

    use super::*;

    #[test]
    fn deleting_a_viewpoint_keeps_the_selected_one() {
        // [A, B, C] with B selected.
        assert_eq!(
            selection_after_delete(Some(1), 0),
            Some(0),
            "A gone: B moves up"
        );
        assert_eq!(selection_after_delete(Some(1), 1), None, "B itself gone");
        assert_eq!(
            selection_after_delete(Some(1), 2),
            Some(1),
            "C gone: B stays"
        );
        assert_eq!(selection_after_delete(None, 0), None);
    }

    #[test]
    fn walk_step_moves_along_heading_and_clamps_elevation() {
        let mut cam = Camera {
            x: 100.0,
            y: 100.0,
            z: 10.0,
            yaw: 0.0, // Facing +y (South)
            ..Camera::default()
        };
        walk_step(&mut cam, 50.0, 20.0, -30.0);
        assert!((cam.x - 80.0).abs() < 1e-6);
        assert!((cam.y - 150.0).abs() < 1e-6);
        assert!(cam.z.abs() < 1e-6);
    }

    #[test]
    fn storey_eye_level_combines_elevation_and_offset() {
        let mut cam = Camera::default();
        apply_storey_eye_level(&mut cam, 350.0, 165.0);
        assert!((cam.z - 515.0).abs() < 1e-6);
    }

    #[test]
    fn compass_label_maps_cardinal_directions() {
        assert_eq!(compass_label(0.0), "S (+y)");
        assert_eq!(compass_label(90.0), "W (-x)");
        assert_eq!(compass_label(-90.0), "E (+x)");
        assert_eq!(compass_label(180.0), "N (-y)");
        assert_eq!(compass_label(-180.0), "N (-y)");
    }

    #[test]
    fn panel_toggles_visitor_and_saves_viewpoint() {
        let document = SharedDocument::new(Document::default());
        let mut h = Harness::builder()
            .with_size(egui::vec2(1280.0, 800.0))
            .with_step_dt(1.0 / 60.0)
            .build_eframe(move |cc| NewEraApp::new(cc, document, None));
        h.run_steps(4);

        assert!(!h.state().camera_control.open);
        h.state_mut().camera_control.open = true;
        h.run_steps(3);

        h.get_by_label("Controle de câmera");
        h.get_by_label("Em pé 165 cm").click();
        h.run_steps(3);

        let visitor_z = h
            .state()
            .scene
            .visitor
            .as_ref()
            .expect("visitor active")
            .camera
            .z;
        assert!((visitor_z - 165.0).abs() < 1e-6);

        h.state_mut().camera_control.save_name = "Test Floor Eye".to_owned();
        h.run_steps(2);
        h.get_by_label("Salvar ponto de vista").click();
        h.run_steps(3);

        let stored = h.state().document.read().home().cameras.stored.clone();
        assert_eq!(stored.len(), 1);
        assert_eq!(stored[0].name.as_deref(), Some("Test Floor Eye"));

        // Move camera and overwrite saved viewpoint in place
        h.get_by_label("N").click();
        h.run_steps(2);
        h.get_by_label("Atualizar Test Floor Eye").click();
        h.run_steps(3);
        let stored = h.state().document.read().home().cameras.stored.clone();
        assert_eq!(stored.len(), 1);
        assert!((stored[0].yaw - 180.0).abs() < 1e-6);

        // Delete saved viewpoint
        h.get_by_label("Excluir Test Floor Eye").click();
        h.run_steps(3);
        assert!(h.state().document.read().home().cameras.stored.is_empty());
    }
}
