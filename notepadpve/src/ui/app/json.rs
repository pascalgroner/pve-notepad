//! JSON tools: one table drives the JSON menu, the action bar and the command palette, shown for
//! JSON tabs (see `crate::core::jsontools`). A second table holds the encoding and converting
//! commands, which work on any file.

use super::*;
use crate::core::{base64, jsontools};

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
    ToCsv,
    Query,
    Outline,
    Compare,
    // Any file.
    FromCsv,
    Base64Encode,
    Base64Decode,
    HtmlToString,
    StringToText,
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
    (Json::ToCsv, "Array of Objects to CSV (New Tab)", "CSV"),
    (Json::Outline, "Outline Tree", "Tree"),
    (Json::Query, "Query by Path\u{2026}", "Query"),
    (Json::Compare, "Compare with Another Tab\u{2026}", "Compare"),
];

/// Commands for any file: they work on the selection, else on the whole document.
pub const CONVERT_COMMANDS: &[(Json, &str)] = &[
    (Json::Base64Encode, "Base64 Encode"),
    (Json::Base64Decode, "Base64 Decode"),
    (Json::HtmlToString, "HTML or Text to JSON String"),
    (Json::StringToText, "JSON String to HTML or Text"),
    (Json::FromCsv, "CSV to JSON Array (New Tab)"),
];

fn starts_group(c: Json) -> bool {
    matches!(c, Json::Validate | Json::Escape | Json::StripComments | Json::ToCsv)
}

impl App {
    pub(super) fn active_is_json(&self) -> bool {
        self.tabs.get(self.active).is_some_and(|t| t.view.syntax.language().is_some_and(|i| crate::core::highlight::LANGS[i].name == "JSON"))
    }

    pub(super) fn json_action(&mut self, cmd: Json, ctx: &egui::Context) {
        ctx.request_repaint();
        match cmd {
            Json::CopyPath => return self.copy_json_path(ctx),
            Json::Outline => return self.toggle_json_outline(),
            Json::Query => {
                self.dialog = Some(Dialog::JsonQuery { path: "$".into(), error: None, fresh: true });
                return;
            }
            Json::Compare => return self.start_json_compare(),
            Json::ToCsv | Json::FromCsv => return self.csv_action(cmd),
            _ => {}
        }
        let edits = cmd != Json::Validate;
        if edits && self.preview_mode(ctx) == "preview" {
            return self.say(crate::ui::keys("Switch to the source to edit (Ctrl+Shift+U)"));
        }
        if matches!(cmd, Json::Base64Encode | Json::Base64Decode | Json::HtmlToString | Json::StringToText) {
            return self.convert_action(cmd);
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
            _ => return,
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

    /// The selected text, else the whole document; `None` in column mode.
    fn selection_or_all(&mut self) -> Option<String> {
        let t = self.tabs.get(self.active)?;
        if t.view.column_mode || t.view.editor.column.is_some() {
            self.say("These commands do not work in column mode");
            return None;
        }
        let e = &t.view.editor;
        Some(if e.sel.is_empty() { e.text() } else { e.selected_text() })
    }

    /// Replace the selection (or everything) with its encoded or decoded form, as one undo step.
    fn convert_action(&mut self, cmd: Json) {
        let Some(text) = self.selection_or_all() else { return };
        let new = match cmd {
            Json::Base64Encode => Ok(base64::encode(text.as_bytes())),
            Json::Base64Decode => base64::decode(&text).ok_or("This is not Base64").and_then(|b| String::from_utf8(b).map_err(|_| "The decoded data is not text")),
            Json::HtmlToString => Ok(jsontools::html_to_string(&text.replace("\r\n", "\n"))),
            _ => jsontools::unescape(&text).map_err(|e| e.what),
        };
        let new = match new {
            Ok(n) if n == text => return self.say("Nothing to change here"),
            Ok(n) => n,
            Err(why) => return self.say(why),
        };
        if let Some(t) = self.tabs.get_mut(self.active) {
            let e = &mut t.view.editor;
            if e.sel.is_empty() {
                e.select_range(0, e.len());
            }
            e.insert(&new);
            t.view.follow_caret = true;
            t.view.want_focus = true;
        }
    }

    /// Show a result in a new tab of the given language; the source stays as it is.
    pub(super) fn open_result(&mut self, text: &str, language: &str) {
        let Some(eol) = self.tabs.get(self.active).map(|t| t.view.editor.doc.meta.eol) else { return };
        let language = crate::core::highlight::LANGS.iter().position(|l| l.name == language);
        self.new_untitled();
        let t = &mut self.tabs[self.active];
        t.view.editor.doc.meta.eol = eol;
        t.view.editor.insert(&text.replace('\n', eol.as_str()));
        t.view.editor.move_to(0, false);
        t.view.lang_manual = language.is_some();
        t.view.syntax.set_language(language);
    }

    fn csv_action(&mut self, cmd: Json) {
        let Some(text) = self.selection_or_all() else { return };
        let (result, language) = match cmd {
            Json::ToCsv => (jsontools::array_to_csv(text.trim().trim_end_matches(',')), ""),
            _ => (jsontools::csv_to_array(&text), "JSON"),
        };
        match result {
            Ok(new) => self.open_result(&new, language),
            Err(e) if cmd == Json::ToCsv => self.say(format!("{} (select the array, or use a document that is one)", e.what)),
            Err(e) => self.say(format!("This is not CSV: {}", e.what)),
        }
    }

    pub(super) fn convert_menu(&mut self, ui: &mut egui::Ui) {
        ui.set_min_width(260.0);
        let mut chosen = None;
        for (cmd, label) in CONVERT_COMMANDS {
            if ui.button(*label).clicked() {
                chosen = Some(*cmd);
            }
        }
        ui.label(egui::RichText::new("Selection, or everything if nothing is selected").weak().small());
        if let Some(cmd) = chosen {
            ui.close_menu();
            let ctx = ui.ctx().clone();
            self.json_action(cmd, &ctx);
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
        let error = self.json_error();
        let mut go = false;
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
                    if let Some((_, message)) = &error {
                        ui.separator();
                        let text = egui::RichText::new(message).color(egui::Color32::from_rgb(224, 62, 62));
                        go = ui.add(egui::Button::new(text).frame(false)).on_hover_text("Go to the error").clicked();
                    }
                });
            });
        });
        if let (true, Some((at, _))) = (go, error) {
            self.go_to_char(at);
        }
        if let Some(cmd) = chosen {
            self.json_action(cmd, ctx);
        }
    }
}
