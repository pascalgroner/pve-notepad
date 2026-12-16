//! JSON tools: one table drives the JSON menu, the action bar and the command palette, shown for
//! JSON tabs (see `crate::core::jsontools`).

use super::*;
use crate::core::jsontools;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Json {
    Format,
    Minify,
    SortKeys,
    Validate,
    CopyPath,
    Escape,
    Unescape,
    StripComments,
    LinesToArray,
    ArrayToLines,
}

/// Command, menu label, action bar text.
pub const JSON_COMMANDS: &[(Json, &str, &str)] = &[
    (Json::Format, "Format (Indent)", "Format"),
    (Json::Minify, "Minify", "Minify"),
    (Json::SortKeys, "Sort Names and Format", "Sort"),
    (Json::Validate, "Validate", "Check"),
    (Json::CopyPath, "Copy Path at Cursor", "Path"),
    (Json::Escape, "Escape as String", "Escape"),
    (Json::Unescape, "Unescape String", "Unescape"),
    (Json::StripComments, "Remove Comments and Trailing Commas", "Uncomment"),
    (Json::LinesToArray, "JSON Lines to Array", "Array"),
    (Json::ArrayToLines, "Array to JSON Lines", "Lines"),
];

fn starts_group(c: Json) -> bool {
    matches!(c, Json::Validate | Json::Escape | Json::StripComments)
}

impl App {
    pub(super) fn active_is_json(&self) -> bool {
        self.tabs.get(self.active).is_some_and(|t| t.view.syntax.language().is_some_and(|i| crate::core::highlight::LANGS[i].name == "JSON"))
    }

    pub(super) fn json_action(&mut self, cmd: Json, ctx: &egui::Context) {
        ctx.request_repaint();
        if cmd == Json::CopyPath {
            return self.copy_json_path(ctx);
        }
        let edits = cmd != Json::Validate;
        if edits && self.preview_mode(ctx) == "preview" {
            return self.say(crate::ui::keys("Switch to the source to edit (Ctrl+Shift+U)"));
        }
        let selected = self.tabs.get(self.active).is_some_and(|t| !t.view.editor.sel.is_empty());
        let Some((l1, l2, lines)) = self.tool_lines() else { return };
        let text = lines.join("\n");
        // A selected value cut out of a larger document keeps its indentation and the comma after it.
        let body = text.trim_start();
        let indent = text[..text.len() - body.len()].rsplit('\n').next().unwrap_or("").to_owned();
        let body = body.trim_end();
        let (body, comma) = match body.strip_suffix(',') {
            Some(b) if selected && !matches!(cmd, Json::Escape | Json::StripComments | Json::LinesToArray) => (b, ","),
            _ => (body, ""),
        };
        let skipped = text.len() - text.trim_start().len();
        let result = match cmd {
            Json::Format => jsontools::format(body),
            Json::Minify => jsontools::minify(body),
            Json::SortKeys => jsontools::sort_keys(body),
            Json::Validate => jsontools::parse(body).map(|_| String::new()),
            Json::Escape => Ok(jsontools::escape(body)),
            Json::Unescape => jsontools::unescape(body),
            Json::StripComments => jsontools::strip_comments(body),
            Json::LinesToArray => jsontools::lines_to_array(body),
            Json::ArrayToLines => jsontools::array_to_lines(body),
            Json::CopyPath => return,
        };
        match result {
            Ok(_) if cmd == Json::Validate => self.say("Valid JSON"),
            Ok(new) => {
                let new: Vec<String> = format!("{new}{comma}").replace("\r\n", "\n").split('\n').map(|l| format!("{indent}{l}")).collect();
                self.put_lines(l1, l2, Ok(new));
            }
            Err(e) => {
                // Put the cursor where the text stops being JSON.
                let (line, col) = jsontools::Error { at: e.at + skipped, what: e.what }.line_col(&text);
                if let Some(t) = self.tabs.get_mut(self.active) {
                    let ed = &mut t.view.editor;
                    let row = (l1 + line - 1).min(ed.line_count() - 1);
                    ed.move_to((ed.line_start(row) + col - 1).min(ed.len()), false);
                    t.view.follow_caret = true;
                    t.view.want_focus = true;
                }
                self.say(format!("Line {}, column {col}: {}", l1 + line, e.what));
            }
        }
    }

    fn copy_json_path(&mut self, ctx: &egui::Context) {
        let Some(t) = self.tabs.get(self.active) else { return };
        let text = t.view.editor.text();
        let at = text.char_indices().nth(t.view.editor.sel.head).map_or(text.len(), |(i, _)| i);
        match jsontools::path_at(&text, at) {
            Ok(path) => {
                ctx.copy_text(path.clone());
                self.say(format!("Copied {path}"));
            }
            Err(e) => {
                let (line, col) = e.line_col(&text);
                self.say(format!("Line {line}, column {col}: {}", e.what));
            }
        }
    }

    pub(super) fn json_menu(&mut self, ui: &mut egui::Ui) {
        ui.set_min_width(260.0);
        let mut chosen = None;
        for (cmd, label, _) in JSON_COMMANDS {
            if starts_group(*cmd) {
                ui.separator();
            }
            if ui.add(mi(label, "")).clicked() {
                chosen = Some(*cmd);
            }
        }
        ui.label(egui::RichText::new("Selected lines, or all lines if nothing is selected").weak().small());
        if let Some(cmd) = chosen {
            ui.close_menu();
            let ctx = ui.ctx().clone();
            self.json_action(cmd, &ctx);
        }
    }

    /// The bar under the menu for JSON documents.
    pub(super) fn json_bar(&mut self, ctx: &egui::Context) {
        if !self.active_is_json() {
            return;
        }
        let mut chosen = None;
        egui::TopBottomPanel::top("json_bar").frame(egui::Frame::none().fill(ctx.style().visuals.panel_fill).inner_margin(egui::Margin::symmetric(6.0, 1.0))).show(ctx, |ui| {
            egui::ScrollArea::horizontal().id_salt("json_scroll").show(ui, |ui| {
                ui.horizontal(|ui| {
                    for (cmd, label, short) in JSON_COMMANDS {
                        if starts_group(*cmd) {
                            ui.separator();
                        }
                        if ui.add(egui::Button::new(*short).frame(false).min_size(egui::vec2(28.0, 24.0))).on_hover_text(*label).clicked() {
                            chosen = Some(*cmd);
                        }
                    }
                });
            });
        });
        if let Some(cmd) = chosen {
            self.json_action(cmd, ctx);
        }
    }
}
