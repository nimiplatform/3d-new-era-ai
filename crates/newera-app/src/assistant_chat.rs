//! How the assistant's conversation looks: the person's requests as bubbles
//! on the right, the replies as text on the left with a little markdown, and
//! the tools one request called folded into a single "working" row that says
//! in words what is being done.
//!
//! Plain drawing, with no state of the session: [`crate::assistant`] holds the
//! conversation and calls these.

use eframe::egui::{
    self, Align, Color32, CornerRadius, FontId, Layout, Margin, RichText, Stroke, TextFormat,
    TextStyle, text::LayoutJob,
};

use crate::icon;

/// The tools one request called, drawn as one row.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub(crate) struct Work {
    pub(crate) steps: Vec<Step>,
    /// The request has ended.
    pub(crate) done: bool,
    /// The person unfolded the list of steps.
    pub(crate) open: bool,
}

/// One tool call.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Step {
    pub(crate) tool: String,
    /// `None` while it runs.
    pub(crate) ok: Option<bool>,
}

impl Work {
    /// The model called a tool.
    pub(crate) fn called(&mut self, tool: String) {
        self.steps.push(Step { tool, ok: None });
    }

    /// The tool answered: the latest call of it still running, or a step of
    /// its own when its call was never heard (an older session).
    pub(crate) fn answered(&mut self, tool: String, ok: bool) {
        match self
            .steps
            .iter_mut()
            .rev()
            .find(|s| s.tool == tool && s.ok.is_none())
        {
            Some(step) => step.ok = Some(ok),
            None => self.steps.push(Step { tool, ok: Some(ok) }),
        }
    }

    /// Whatever the request left running is over.
    pub(crate) fn finish(&mut self) {
        self.done = true;
        for step in &mut self.steps {
            step.ok.get_or_insert(false);
        }
    }

    fn failed(&self) -> usize {
        self.steps.iter().filter(|s| s.ok == Some(false)).count()
    }
}

/// What a tool is doing, in words: `home` reads the project, `place` puts
/// furniture in. A tool with no words of its own is "working".
pub(crate) fn step_label(tool: &str) -> &'static str {
    match tool {
        "home" | "sessions" => crate::i18n::tr("Lendo o projeto"),
        "layout" | "measure" => crate::i18n::tr("Conferindo o layout"),
        "catalog" | "library" | "edit_library" => crate::i18n::tr("Procurando no catálogo"),
        "place" | "arrange" | "model" | "edit_model" => crate::i18n::tr("Colocando móveis"),
        "materials" => crate::i18n::tr("Escolhendo acabamentos"),
        "joinery" | "cabinet_run" => crate::i18n::tr("Projetando a marcenaria"),
        "ergonomics" | "quantities" | "summary" | "accept" => {
            crate::i18n::tr("Verificando o projeto")
        }
        t if t.starts_with("render") => crate::i18n::tr("Gerando imagem"),
        t if t == "create"
            || t == "update"
            || t == "delete"
            || t == "fit_roof"
            || t == "background"
            || t.starts_with("edit_") =>
        {
            crate::i18n::tr("Desenhando a planta")
        }
        _ => crate::i18n::tr("Trabalhando…"),
    }
}

/// The person's request: a bubble on the right.
pub(crate) fn you(ui: &mut egui::Ui, text: &str) {
    let t = crate::theme::of(ui.visuals());
    let widest = (ui.available_width() * 0.85).max(80.0);
    ui.with_layout(Layout::top_down(Align::Max), |ui| {
        egui::Frame::new()
            .fill(t.accent_soft)
            .corner_radius(CornerRadius {
                nw: 12,
                ne: 12,
                sw: 12,
                se: 4,
            })
            .inner_margin(Margin::symmetric(11, 7))
            .show(ui, |ui| {
                ui.set_max_width(widest);
                ui.with_layout(Layout::top_down(Align::Min), |ui| {
                    ui.add(egui::Label::new(RichText::new(text).color(t.ink)).wrap());
                });
            });
    });
}

/// A reply: text on the left, with bold, lists, headings and code.
pub(crate) fn said(ui: &mut egui::Ui, text: &str) {
    ui.with_layout(Layout::top_down(Align::Min), |ui| markdown(ui, text));
}

/// A note from the panel itself (an ending, a refusal): quiet, with a mark.
pub(crate) fn note(ui: &mut egui::Ui, text: &str, color: Color32) {
    ui.horizontal_top(|ui| {
        ui.spacing_mut().item_spacing.x = 6.0;
        ui.label(RichText::new(icon::INFO).color(color));
        ui.add(egui::Label::new(RichText::new(text).color(color)).wrap());
    });
}

/// The row of one request's work: what it is doing now, and the steps
/// behind a toggle. Says "thinking" before the first tool.
pub(crate) fn work(ui: &mut egui::Ui, w: &mut Work, running: bool) {
    let t = crate::theme::of(ui.visuals());
    let live = running && !w.done;
    if w.steps.is_empty() && !live {
        return;
    }
    egui::Frame::new()
        .fill(t.card)
        .stroke(Stroke::new(1.0, t.rule))
        .corner_radius(10)
        .inner_margin(Margin::symmetric(10, 6))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 7.0;
                if live {
                    ui.add(egui::Spinner::new().size(13.0).color(t.accent));
                    let now = w.steps.last().map_or_else(
                        || crate::i18n::tr("Pensando…"),
                        |step| step_label(&step.tool),
                    );
                    ui.label(RichText::new(now).color(t.ink));
                } else {
                    let failed = w.failed();
                    let (mark, color) = if failed == 0 {
                        (icon::CHECK_CIRCLE, t.ok)
                    } else {
                        (icon::WARNING, t.warn)
                    };
                    ui.label(RichText::new(mark).color(color));
                    ui.label(RichText::new(crate::i18n::tr("Feito")).color(t.ink_dim));
                }
                if !w.steps.is_empty() {
                    let count = crate::i18n::count_of("{} passo|{} passos", w.steps.len() as u64);
                    let caret = if w.open {
                        icon::CARET_UP
                    } else {
                        icon::CARET_DOWN
                    };
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        let toggle = ui
                            .add(
                                egui::Button::new(
                                    RichText::new(format!("{count} {caret}"))
                                        .small()
                                        .color(t.ink_faint),
                                )
                                .frame(false),
                            )
                            .on_hover_text(crate::i18n::tr("Ver os passos"));
                        if toggle.clicked() {
                            w.open = !w.open;
                        }
                    });
                }
            });
            if w.open {
                ui.add_space(2.0);
                for step in &w.steps {
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = 6.0;
                        let (mark, color) = match step.ok {
                            Some(true) => (icon::CHECK_CIRCLE, t.ok),
                            Some(false) => (icon::X_CIRCLE, t.warn),
                            None => ("·", t.accent),
                        };
                        ui.label(RichText::new(mark).color(color));
                        ui.label(RichText::new(step_label(&step.tool)).color(t.ink_dim));
                        ui.label(
                            RichText::new(&step.tool)
                                .font(FontId::monospace(10.5))
                                .color(t.ink_faint),
                        );
                    });
                }
            }
        });
}

/// A chip: a short rounded button, quiet until pointed at.
pub(crate) fn chip(ui: &mut egui::Ui, text: impl Into<RichText>) -> egui::Response {
    let t = crate::theme::of(ui.visuals());
    ui.add(
        egui::Button::new(text.into().color(t.ink_dim))
            .fill(t.card)
            .stroke(Stroke::new(1.0, t.rule_strong))
            .corner_radius(14)
            .min_size(egui::vec2(0.0, 26.0)),
    )
}

/// The panel's one call to act: filled with the accent.
pub(crate) fn accent_button(ui: &mut egui::Ui, text: &str) -> egui::Response {
    let t = crate::theme::of(ui.visuals());
    ui.add(
        egui::Button::new(
            RichText::new(text)
                .color(if t.dark { t.deep } else { t.raised })
                .strong(),
        )
        .fill(t.accent)
        .stroke(Stroke::NONE)
        .corner_radius(8)
        .min_size(egui::vec2(0.0, 28.0)),
    )
}

/// A second choice beside the accent: a hairline, no fill.
pub(crate) fn quiet_button(ui: &mut egui::Ui, text: &str) -> egui::Response {
    let t = crate::theme::of(ui.visuals());
    ui.add(
        egui::Button::new(RichText::new(text).color(t.ink))
            .fill(Color32::TRANSPARENT)
            .stroke(Stroke::new(1.0, t.rule_strong))
            .corner_radius(8)
            .min_size(egui::vec2(0.0, 28.0)),
    )
}

/// A card on the conversation's background.
pub(crate) fn card<R>(ui: &mut egui::Ui, add: impl FnOnce(&mut egui::Ui) -> R) -> R {
    let t = crate::theme::of(ui.visuals());
    egui::Frame::new()
        .fill(t.card)
        .stroke(Stroke::new(1.0, t.rule))
        .corner_radius(10)
        .inner_margin(Margin::same(10))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            add(ui)
        })
        .inner
}

/// Markdown, the little of it a reply uses: `**bold**`, `` `code` ``, lists
/// (`-`, `*`, `1.`), headings and fenced code. Anything else shows as written.
fn markdown(ui: &mut egui::Ui, text: &str) {
    let t = crate::theme::of(ui.visuals());
    let body = TextStyle::Body.resolve(ui.style());
    let mono = TextStyle::Monospace.resolve(ui.style());
    let plain = ui.visuals().text_color();
    let strong = ui.visuals().strong_text_color();
    let looks = Looks {
        body,
        mono: mono.clone(),
        plain,
        strong,
        code_bg: t.inset,
    };
    let mut fenced = false;
    for line in text.lines() {
        let trimmed = line.trim_start();
        if trimmed.starts_with("```") {
            fenced = !fenced;
            continue;
        }
        if fenced {
            ui.label(RichText::new(line).font(mono.clone()).color(plain));
            continue;
        }
        if trimmed.is_empty() {
            ui.add_space(4.0);
            continue;
        }
        let depth = (line.len() - trimmed.len()) / 2;
        let (marker, rest) = list_marker(trimmed);
        let (heading, rest) = match rest.trim_start_matches('#') {
            r if r.len() < rest.len() && r.starts_with(' ') => (true, r.trim_start()),
            _ => (false, rest),
        };
        let job = inline(rest, &looks, heading, ui.available_width());
        match marker {
            Some(marker) => {
                ui.horizontal_top(|ui| {
                    #[allow(clippy::cast_precision_loss)]
                    ui.add_space(4.0 + 12.0 * depth as f32);
                    ui.spacing_mut().item_spacing.x = 6.0;
                    ui.label(RichText::new(marker).color(t.ink_faint));
                    ui.add(egui::Label::new(job).wrap());
                });
            }
            None => {
                ui.add(egui::Label::new(job).wrap());
            }
        }
    }
}

struct Looks {
    body: FontId,
    mono: FontId,
    plain: Color32,
    strong: Color32,
    code_bg: Color32,
}

/// The bullet or number a list line starts with, and the line after it.
fn list_marker(line: &str) -> (Option<String>, &str) {
    for bullet in ["- ", "* ", "• "] {
        if let Some(rest) = line.strip_prefix(bullet) {
            return (Some("•".to_owned()), rest);
        }
    }
    let digits = line.chars().take_while(char::is_ascii_digit).count();
    if digits > 0
        && let Some(rest) = line[digits..].strip_prefix(". ")
    {
        return (Some(format!("{}.", &line[..digits])), rest);
    }
    (None, line)
}

/// One line's bold and code, as one piece of text that wraps.
fn inline(text: &str, looks: &Looks, heading: bool, width: f32) -> LayoutJob {
    let mut job = LayoutJob::default();
    job.wrap.max_width = width;
    let mut bold = heading;
    let mut rest = text;
    let push = |job: &mut LayoutJob, piece: &str, bold: bool, code: bool| {
        if piece.is_empty() {
            return;
        }
        let format = if code {
            TextFormat {
                font_id: looks.mono.clone(),
                color: looks.plain,
                background: looks.code_bg,
                ..TextFormat::default()
            }
        } else {
            TextFormat {
                font_id: looks.body.clone(),
                color: if bold { looks.strong } else { looks.plain },
                ..TextFormat::default()
            }
        };
        job.append(piece, 0.0, format);
    };
    while !rest.is_empty() {
        let next = [rest.find("**"), rest.find('`')]
            .into_iter()
            .flatten()
            .min()
            .unwrap_or(rest.len());
        if next > 0 {
            push(&mut job, &rest[..next], bold, false);
            rest = &rest[next..];
            continue;
        }
        if let Some(after) = rest.strip_prefix("**") {
            // A "**" with no partner is two stars.
            if bold || after.contains("**") {
                bold = !bold;
            } else {
                push(&mut job, "**", bold, false);
            }
            rest = after;
        } else if let Some(after) = rest.strip_prefix('`') {
            if let Some(end) = after.find('`') {
                push(&mut job, &after[..end], bold, true);
                rest = &after[end + 1..];
            } else {
                push(&mut job, "`", bold, false);
                rest = after;
            }
        }
    }
    job
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Calls and answers become one row of steps, each answer on its call.
    #[test]
    fn a_request_s_tools_become_steps() {
        let mut w = Work::default();
        w.called("home".into());
        w.called("place".into());
        w.answered("home".into(), true);
        assert_eq!(w.steps[0].ok, Some(true));
        assert_eq!(w.steps[1].ok, None, "still running");
        w.answered("layout".into(), false);
        assert_eq!(w.steps.len(), 3, "an answer never called is a step");
        w.finish();
        assert!(w.done);
        assert_eq!(w.steps[1].ok, Some(false), "cut short");
        assert_eq!(w.failed(), 2);
    }

    /// Every tool reads as words, and a new one still reads as something.
    #[test]
    fn steps_say_what_they_do() {
        assert_eq!(step_label("home"), "Lendo o projeto");
        assert_eq!(step_label("layout"), "Conferindo o layout");
        assert_eq!(step_label("catalog"), "Procurando no catálogo");
        assert_eq!(step_label("place"), "Colocando móveis");
        assert_eq!(step_label("create"), "Desenhando a planta");
        assert_eq!(step_label("edit_walls"), "Desenhando a planta");
        assert_eq!(step_label("render_photo"), "Gerando imagem");
        assert_eq!(step_label("render_plan"), "Gerando imagem");
        assert_eq!(step_label("a_tool_from_next_year"), "Trabalhando…");
        for tool in newera_agent::tools::specs() {
            assert!(!step_label(&tool.name).is_empty(), "{}", tool.name);
        }
    }

    #[test]
    fn list_lines_keep_their_marker() {
        assert_eq!(list_marker("- uma cama"), (Some("•".into()), "uma cama"));
        assert_eq!(list_marker("12. doze"), (Some("12.".into()), "doze"));
        assert_eq!(list_marker("2024 foi"), (None, "2024 foi"));
        assert_eq!(list_marker("**negrito**"), (None, "**negrito**"));
    }

    /// Bold and code are read; stray marks stay as written.
    #[test]
    fn bold_and_code_are_read() {
        let looks = Looks {
            body: FontId::proportional(13.0),
            mono: FontId::monospace(12.0),
            plain: Color32::GRAY,
            strong: Color32::WHITE,
            code_bg: Color32::BLACK,
        };
        let job = inline("a **cama** e `place` 2 ** 3", &looks, false, 300.0);
        assert_eq!(job.text, "a cama e place 2 ** 3");
        let bold: Vec<&str> = job
            .sections
            .iter()
            .filter(|s| s.format.color == Color32::WHITE)
            .map(|s| &job.text[s.byte_range.start.0..s.byte_range.end.0])
            .collect();
        assert_eq!(bold, ["cama"]);
        let code: Vec<&str> = job
            .sections
            .iter()
            .filter(|s| s.format.background == Color32::BLACK)
            .map(|s| &job.text[s.byte_range.start.0..s.byte_range.end.0])
            .collect();
        assert_eq!(code, ["place"]);
        assert_eq!(inline("`aberto", &looks, false, 300.0).text, "`aberto");
    }
}
