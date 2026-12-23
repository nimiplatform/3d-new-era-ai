//! App identity, project links and the license texts shipped with this build.

use eframe::egui;

use crate::{i18n, icon, theme};

const VERSION: &str = env!("CARGO_PKG_VERSION");
const REPOSITORY: &str = env!("CARGO_PKG_REPOSITORY");
const MIT_LICENSE: &str = include_str!("../../../LICENSE-MIT");
const APACHE_LICENSE: &str = include_str!("../../../LICENSE-APACHE");
const PHOSPHOR_LICENSE: &str = include_str!("../assets/Phosphor-LICENSE.txt");

/// Returns true when the dialog is dismissed.
pub(crate) fn show(ctx: &egui::Context) -> bool {
    let mut close = false;
    let response = theme::modal(ctx, egui::Id::unique("about")).show(ctx, |ui| {
        ui.set_width(500.0_f32.min(ctx.content_rect().width() - 32.0));
        theme::title(
            ui,
            &format!("{} {}", icon::INFO, i18n::tr("Sobre o 3D New Era AI")),
        );
        theme::body(ui, |ui| {
            ui.label(egui::RichText::new(i18n::fill("Versão {}", &[&VERSION])).strong());
            ui.label(i18n::tr("Editor de casas, plantas e interiores com IA."));
            ui.add_space(8.0);
            // Keep the copyright holder and year exactly as supplied by the
            // project, including when a later build changes the license file.
            let copyright = MIT_LICENSE
                .lines()
                .find(|line| line.starts_with("Copyright "))
                .expect("the MIT license includes a copyright notice");
            ui.add(egui::Label::new(copyright).wrap());
            ui.label(i18n::tr("MIT ou Apache 2.0, à sua escolha."));
            ui.add_space(8.0);
            ui.horizontal_wrapped(|ui| {
                ui.hyperlink_to(i18n::tr("Site do projeto"), "https://3dneweraai.com/");
                ui.hyperlink_to(i18n::tr("Código-fonte"), REPOSITORY);
                ui.hyperlink_to(
                    i18n::tr("Relatar um problema"),
                    concat!(env!("CARGO_PKG_REPOSITORY"), "/issues/new/choose"),
                );
            });
            ui.add_space(8.0);
            ui.collapsing(i18n::tr("Licenças e créditos"), |ui| {
                ui.hyperlink_to(
                    i18n::tr("Contribuidores"),
                    concat!(env!("CARGO_PKG_REPOSITORY"), "/graphs/contributors"),
                );
                for (name, text) in [("MIT", MIT_LICENSE), ("Apache 2.0", APACHE_LICENSE)] {
                    ui.collapsing(name, |ui| {
                        ui.add(egui::Label::new(text).wrap().selectable(true));
                    });
                }
                ui.collapsing("Phosphor Icons · MIT", |ui| {
                    ui.hyperlink_to("Phosphor Icons", "https://phosphoricons.com/");
                    ui.add(egui::Label::new(PHOSPHOR_LICENSE).wrap().selectable(true));
                });
            });
        });
        theme::footer(ui, |ui| {
            close = theme::primary(ui, i18n::tr("Fechar")).clicked();
            if theme::secondary(ui, i18n::tr("Copiar versão")).clicked() {
                ctx.copy_text(format!("3D New Era AI {VERSION}"));
            }
        });
    });
    close || response.should_close()
}
