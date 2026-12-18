//! XML tools: one table drives the XML menu, the action bar and the command palette, shown for XML
//! tabs (see `crate::core::xmltools`). The first error of the document is underlined while typing.

use super::*;
use crate::core::xmltools;
use crate::ui::editor_view::ViewDiag;

pub const LANGUAGE: &str = "XML";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Xml {
    Format,
    Minify,
    Validate,
    CopyPath,
    StripComments,
    Escape,
    Unescape,
}

/// Command, menu label, action bar text.
pub const XML_COMMANDS: &[(Xml, &str, &str)] = &[
    (Xml::Format, "Format (Indent)", "Format"),
    (Xml::Minify, "Minify", "Minify"),
    (Xml::Validate, "Validate", "Check"),
    (Xml::CopyPath, "Copy Path at Cursor", "Path"),
    (Xml::StripComments, "Remove Comments", "Uncomment"),
    (Xml::Escape, "Escape Text (& < > \" ')", "Escape"),
    (Xml::Unescape, "Unescape Text", "Unescape"),
];

fn starts_group(c: Xml) -> bool {
    matches!(c, Xml::StripComments)
}

impl App {
    pub(super) fn active_is_xml(&self) -> bool {
        self.tabs.get(self.active).is_some_and(|t| t.view.syntax.language().is_some_and(|i| crate::core::highlight::LANGS[i].name == LANGUAGE))
    }

    /// Mark the first error of the active XML tab (after a short pause, up to 2 MB); `false` for other tabs.
    pub(super) fn refresh_xml_check(&mut self, ctx: &egui::Context) -> bool {
        const LIMIT: usize = 2_000_000;
        let xml = self.active_is_xml();
        let Some(t) = self.tabs.get_mut(self.active) else { return false };
        if !xml {
            if t.xml_rev.take().is_some() {
                t.xml_error = None;
                t.view.diagnostics.clear();
                t.view.diag_note.clear();
            }
            return false;
        }
        let rev = t.view.editor.revision();
        if t.xml_rev == Some(rev) || t.loading.is_some() {
            return true;
        }
        let pause = Duration::from_millis(250);
        if t.xml_rev.is_some() && t.last_change.elapsed() < pause {
            ctx.request_repaint_after(pause - t.last_change.elapsed());
            return true;
        }
        t.lint = None;
        t.xml_rev = Some(rev);
        t.xml_error = None;
        t.view.diagnostics.clear();
        t.view.diag_note.clear();
        if t.view.editor.len() <= LIMIT {
            let text = t.view.editor.text();
            if let Some(e) = xmltools::check(&text) {
                let (line, col) = e.line_col(&text);
                let ed = &t.view.editor;
                let row = (line - 1).min(ed.line_count() - 1);
                t.view.diagnostics.push(ViewDiag { line: row, c0: col - 1, c1: col, sev: 0 });
                t.view.diag_note = e.what.clone();
                t.xml_error = Some(((ed.line_start(row) + col - 1).min(ed.len()), format!("Line {line}, column {col}: {}", e.what)));
            }
        }
        ctx.request_repaint();
        true
    }

    /// Replace the selection, else the whole document, as one undo step.
    fn replace_text(&mut self, old: &str, new: String) {
        let tail = if old.ends_with('\n') && !new.ends_with('\n') { "\n" } else { "" };
        let Some(t) = self.tabs.get_mut(self.active) else { return };
        let eol = t.view.editor.doc.meta.eol.as_str();
        let new = format!("{new}{tail}").replace("\r\n", "\n").replace('\n', eol);
        if new == old.replace("\r\n", "\n").replace('\n', eol) {
            return self.say("Nothing to change here");
        }
        let e = &mut t.view.editor;
        if e.sel.is_empty() {
            e.select_range(0, e.len());
        }
        e.insert(&new);
        t.view.follow_caret = true;
        t.view.want_focus = true;
    }

    pub(super) fn xml_action(&mut self, cmd: Xml, ctx: &egui::Context) {
        ctx.request_repaint();
        if cmd == Xml::CopyPath {
            let Some(t) = self.tabs.get(self.active) else { return };
            let text = t.view.editor.text();
            let at = text.char_indices().nth(t.view.editor.sel.head).map_or(text.len(), |(i, _)| i);
            return match xmltools::path_at(&text, at) {
                Ok(path) => {
                    ctx.copy_text(path.clone());
                    self.say(format!("Copied {path}"));
                }
                Err(e) => self.say(format!("Line {}, column {}: {}", e.line_col(&text).0, e.line_col(&text).1, e.what)),
            };
        }
        if cmd != Xml::Validate && self.preview_mode(ctx) == "preview" {
            return self.say(crate::ui::keys("Switch to the source to edit (Ctrl+Shift+U)"));
        }
        let Some(text) = self.selection_or_all() else { return };
        let result = match cmd {
            Xml::Format => xmltools::format(&text, 2),
            Xml::Minify => xmltools::minify(&text),
            Xml::StripComments => xmltools::strip_comments(&text),
            Xml::Validate => match xmltools::check(&text) {
                Some(e) => Err(e),
                None => return self.say("Well-formed XML"),
            },
            Xml::Escape => Ok(xmltools::escape(&text)),
            Xml::Unescape => Ok(xmltools::unescape(&text)),
            Xml::CopyPath => return,
        };
        match result {
            Ok(new) => self.replace_text(&text, new),
            Err(e) => {
                let (line, col) = e.line_col(&text);
                if let Some(t) = self.tabs.get_mut(self.active) {
                    let ed = &mut t.view.editor;
                    let base = if ed.sel.is_empty() { 0 } else { ed.selected_lines().0 };
                    let row = (base + line - 1).min(ed.line_count() - 1);
                    ed.move_to((ed.line_start(row) + col - 1).min(ed.len()), false);
                    t.view.follow_caret = true;
                    t.view.want_focus = true;
                }
                self.say(format!("Line {line}, column {col}: {}", e.what));
            }
        }
    }

    pub(super) fn xml_menu(&mut self, ui: &mut egui::Ui) {
        ui.set_min_width(260.0);
        let mut chosen = None;
        for (cmd, label, _) in XML_COMMANDS {
            if starts_group(*cmd) {
                ui.separator();
            }
            if ui.add(mi(label, "")).clicked() {
                chosen = Some(*cmd);
            }
        }
        ui.label(egui::RichText::new("Selection, or everything if nothing is selected").weak().small());
        if let Some(cmd) = chosen {
            ui.close_menu();
            let ctx = ui.ctx().clone();
            self.xml_action(cmd, &ctx);
        }
    }

    /// The bar under the menu for XML documents.
    pub(super) fn xml_bar(&mut self, ctx: &egui::Context) {
        if !self.active_is_xml() {
            return;
        }
        let mut chosen = None;
        let error = self.tabs.get(self.active).and_then(|t| t.xml_error.clone());
        let mut go = false;
        egui::TopBottomPanel::top("xml_bar").frame(super::markdown::bar_panel_frame(ctx)).show(ctx, |ui| {
            egui::ScrollArea::horizontal().id_salt("xml_scroll").show(ui, |ui| {
                ui.horizontal(|ui| {
                    super::markdown::bar_style(ui);
                    for (cmd, label, short) in XML_COMMANDS {
                        if starts_group(*cmd) {
                            ui.separator();
                        }
                        if super::markdown::bar_button(ui, *short, label) {
                            chosen = Some(*cmd);
                        }
                    }
                    if let Some((_, message)) = &error {
                        ui.separator();
                        let text = egui::RichText::new(message).color(egui::Color32::from_rgb(224, 62, 62));
                        go = super::markdown::bar_button(ui, text, "Go to the error");
                    }
                });
            });
        });
        if let (true, Some((at, _))) = (go, error) {
            self.go_to_char(at);
        }
        if let Some(cmd) = chosen {
            self.xml_action(cmd, ctx);
        }
    }
}
