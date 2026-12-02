//! The classic window (`ui.classicInterface`): a menu bar and two toolbars in place of the ribbon.
//!
//! The menus hold the everyday commands of a word processor and nothing more; everything else
//! stays reachable through the command search and the ribbon (Tools › Ribbon Interface). The
//! formatting toolbar leads with the style list: under semantic editing (`tools.semanticEditing`)
//! it offers styles, character styles, lists and notes, and no fonts, sizes or alignment.
//!
//! Every row and button is bound to a registered command, so the automation interface can do
//! everything this chrome does, and each takes its enabled, checked and shortcut state from it.

use craft::menu::CommandRef;
use craft::ui::buttons::{IconButton, ToggleButton};
use craft::ui::contract::{Bind, Entry, Gap, Props as _, Show as _, ShowContainer as _};
use craft::ui::display::Divider;
use craft::ui::layout_components::Row;
use craft::ui::menu::{Menu, MenuBar, MenuItem, MenuTitle};
use craft::ui::pickers::Select;
use egui::Ui;
use serde_json::{Value, json};

use crate::WordApp;

/// A menu row bound to command `id`, labelled `label` (`&` marks the mnemonic).
fn row(ui: &mut Ui, id: &str, label: &str) {
    MenuItem::command(CommandRef::new(id)).label(tl!(label).to_string()).show(ui);
}

/// A menu row bound to command `id` with `params`.
fn row_with(ui: &mut Ui, id: &str, params: Value, label: &str) {
    MenuItem::command(CommandRef::with_params(id, params)).label(tl!(label).to_string()).show(ui);
}

/// A menu row with a check mark.
fn check(ui: &mut Ui, id: &str, params: Value, label: &str, on: bool) {
    MenuItem::command(CommandRef::with_params(id, params)).label(tl!(label).to_string()).check(on).show(ui);
}

fn sep(ui: &mut Ui) {
    Divider::horizontal().show(ui);
}

/// What the menus show checked, read before they draw (their bodies can't borrow the app).
struct Marks {
    semantic: bool,
    ruler: bool,
    nav: bool,
    marks: bool,
    styles_pane: bool,
    track: bool,
    mode: wordcraft_layout::ViewMode,
}

impl Marks {
    fn of(app: &WordApp) -> Self {
        let v = &app.session.view;
        Marks {
            semantic: app.session.semantic,
            ruler: v.ruler,
            nav: v.nav_pane,
            marks: v.marks,
            styles_pane: v.styles_pane,
            track: app.session.doc.settings.track_changes,
            mode: v.mode,
        }
    }
}

/// The menu bar: File, Edit, View, Insert, Format, Tools, Table, Window and Help.
pub(crate) fn menu_bar(ui: &mut Ui, app: &mut WordApp) {
    let m = Marks::of(app);
    let titles = vec![
        MenuTitle::new(tl!("&File").to_string(), |ui| {
            row(ui, "file.new", "&New");
            row(ui, "file.open", "&Open…");
            row(ui, "file.closeDocument", "&Close");
            sep(ui);
            row(ui, "file.save", "&Save");
            row(ui, "file.saveAs", "Save &As…");
            row(ui, "file.exportPdf", "&Export as PDF…");
            sep(ui);
            row(ui, "layout.pageSetup", "Page Set&up…");
            row(ui, "file.print", "&Print…");
            sep(ui);
            row(ui, "file.properties", "Propert&ies");
            sep(ui);
            row(ui, "file.close", "E&xit");
        }),
        MenuTitle::new(tl!("&Edit").to_string(), |ui| {
            row(ui, "edit.undo", "&Undo");
            row(ui, "edit.redo", "&Redo");
            sep(ui);
            row(ui, "edit.cut", "Cu&t");
            row(ui, "edit.copy", "&Copy");
            row(ui, "edit.paste", "&Paste");
            row(ui, "edit.pasteText", "Paste &Text Only");
            sep(ui);
            row(ui, "select.all", "Select A&ll");
            sep(ui);
            row(ui, "edit.find", "&Find…");
            row(ui, "edit.replace", "R&eplace…");
            row(ui, "edit.goto", "&Go To…");
        }),
        MenuTitle::new(tl!("&View").to_string(), |ui| {
            use wordcraft_layout::ViewMode;
            check(ui, "view.draft", json!({}), "&Normal", m.mode == ViewMode::Draft);
            check(ui, "view.printLayout", json!({}), "&Page Layout", m.mode == ViewMode::Print);
            check(ui, "view.outline", json!({}), "&Outline", m.mode == ViewMode::Outline);
            sep(ui);
            check(ui, "view.ruler", json!({}), "&Ruler", m.ruler);
            check(ui, "view.navigationPane", json!({}), "Document &Map", m.nav);
            check(ui, "view.stylesPane", json!({}), "&Styles Pane", m.styles_pane);
            check(ui, "view.marks", json!({}), "Show &¶", m.marks);
            sep(ui);
            row(ui, "insert.editHeader", "&Header and Footer");
            row(ui, "references.notes", "Foot&notes");
            sep(ui);
            row(ui, "view.fullScreenView", "F&ull Screen");
            row(ui, "view.zoomIn", "Zoom &In");
            row(ui, "view.zoomOut", "Zoom O&ut");
            row(ui, "view.pageWidth", "Page &Width");
        }),
        MenuTitle::new(tl!("&Insert").to_string(), |ui| {
            row(ui, "insert.pageBreak", "&Break");
            row_with(ui, "insert.pageNumber", json!({"position": "bottom", "align": "center"}), "Page N&umbers");
            row(ui, "insert.dateTime", "Date and &Time…");
            row(ui, "insert.symbol", "&Symbol…");
            sep(ui);
            row(ui, "references.footnote", "Foot&note");
            row(ui, "references.caption", "&Caption…");
            row(ui, "insert.crossReference", "Cross-&reference…");
            row(ui, "references.toc", "Table of C&ontents");
            row(ui, "references.citation", "C&itation…");
            row(ui, "references.bibliography", "Bibli&ography");
            sep(ui);
            row(ui, "insert.picture", "&Picture…");
            row(ui, "insert.equation", "&Equation");
            row(ui, "insert.link", "Hyper&link…");
            row(ui, "insert.bookmark", "Boo&kmark…");
            sep(ui);
            row(ui, "insert.textFromFile", "&File…");
        }),
        MenuTitle::new(tl!("F&ormat").to_string(), |ui| {
            row(ui, "styles.pane", "&Style…");
            row(ui, "styles.manage", "&Manage Styles…");
            row(ui, "styles.updateToMatch", "&Update Style to Match");
            sep(ui);
            row(ui, "para.bodyText", "Body &Text");
            Menu::submenu_row(ui, tl!("&Heading").to_string(), |ui, _| {
                row(ui, "para.heading1", "Heading &1");
                row(ui, "para.heading2", "Heading &2");
                row(ui, "para.heading3", "Heading &3");
                row(ui, "para.heading4", "Heading &4");
            });
            row(ui, "para.quote", "&Quote");
            row(ui, "para.codeBlock", "Code Bloc&k");
            row(ui, "format.code", "Inline C&ode");
            sep(ui);
            row(ui, "para.bullets", "&Bullets");
            row(ui, "para.numbering", "&Numbering");
            row(ui, "layout.columns", "&Columns…");
            sep(ui);
            row(ui, "format.clear", "C&lear Direct Formatting");
            row(ui, "design.manuscript", "Manuscript &Defaults");
            // Direct formatting has no place under semantic editing: its dialogs go with it.
            if !m.semantic {
                sep(ui);
                row(ui, "format.fontDialog", "&Font…");
                row(ui, "para.dialog", "&Paragraph…");
            }
        }),
        MenuTitle::new(tl!("&Tools").to_string(), |ui| {
            row(ui, "review.spelling", "&Spelling and Grammar…");
            row(ui, "review.language", "&Language…");
            row(ui, "review.wordCount", "&Word Count…");
            row(ui, "review.thesaurus", "&Thesaurus…");
            row(ui, "layout.hyphenation", "&Hyphenation…");
            sep(ui);
            check(ui, "review.trackChanges", json!({}), "Track &Changes", m.track);
            row(ui, "review.newComment", "New Co&mment");
            sep(ui);
            check(ui, "tools.semanticEditing", json!({}), "Se&mantic Editing", m.semantic);
            row(ui, "tools.autocorrect", "&AutoCorrect…");
            row_with(ui, "ui.classicInterface", json!({"value": false}), "&Ribbon Interface");
            sep(ui);
            row(ui, "file.options", "&Options…");
        }),
        MenuTitle::new(tl!("T&able").to_string(), |ui| {
            row(ui, "insert.table", "&Insert Table…");
            Menu::submenu_row(ui, tl!("Insert &Rows and Columns").to_string(), |ui, _| {
                row(ui, "table.insertRowAbove", "Rows &Above");
                row(ui, "table.insertRowBelow", "Rows &Below");
                row(ui, "table.insertColumnLeft", "Columns to the &Left");
                row(ui, "table.insertColumnRight", "Columns to the &Right");
            });
            Menu::submenu_row(ui, tl!("&Delete").to_string(), |ui, _| {
                row(ui, "table.deleteRow", "&Rows");
                row(ui, "table.deleteColumn", "&Columns");
                row(ui, "table.deleteTable", "&Table");
            });
            sep(ui);
            row(ui, "table.merge", "&Merge Cells");
            row(ui, "table.split", "S&plit Cells…");
            row(ui, "table.selectTable", "Select &Table");
            sep(ui);
            row(ui, "table.repeatHeader", "&Heading Rows Repeat");
            row(ui, "table.fromText", "Con&vert Text to Table…");
            row(ui, "table.toText", "Convert Table to Te&xt…");
            row(ui, "table.sort", "&Sort…");
            row(ui, "table.formula", "F&ormula…");
        }),
        MenuTitle::new(tl!("&Window").to_string(), |ui| {
            row(ui, "view.newWindow", "&New Window");
            row(ui, "view.arrangeAll", "&Arrange All");
            row(ui, "view.split", "&Split");
            row(ui, "view.switchWindows", "S&witch Windows");
        }),
        MenuTitle::new(tl!("&Help").to_string(), |ui| {
            row(ui, "tools.search", "&Search Commands…");
            row_with(ui, "ui.dialog", json!({"name": "about"}), "&About");
        }),
    ];
    MenuBar::new(tl!("Menu bar").to_string(), titles).show(ui);
}

/// A toolbar button bound to command `id`, its icon alone, named and tipped `tip`.
fn button(ui: &mut Ui, icon: &'static str, tip: &str, command: CommandRef) {
    IconButton::command(crate::icons::spec(icon), command).label(tl!(tip).to_string()).tooltip(tl!(tip).to_string()).show(ui);
}

/// A toolbar button that stays down while its state holds.
fn toggle(ui: &mut Ui, icon: &'static str, tip: &str, command: CommandRef, on: bool) {
    ToggleButton::command(command).icon(crate::icons::spec(icon)).icon_only().selected(on).tooltip(tl!(tip).to_string()).show(ui);
}

fn bar_gap(ui: &mut Ui) {
    Divider::vertical().show(ui);
}

/// The standard toolbar over the formatting toolbar.
pub(crate) fn toolbars(ui: &mut Ui, app: &mut WordApp) {
    ui.vertical(|ui| {
        standard(ui, app);
        formatting(ui, app);
    });
}

fn standard(ui: &mut Ui, app: &mut WordApp) {
    let marks = app.session.view.marks;
    Row::new().gap(Gap::None).show(ui, |ui, _| {
        button(ui, "file", "New", CommandRef::new("file.new"));
        button(ui, "open", "Open", CommandRef::new("file.open"));
        button(ui, "save", "Save", CommandRef::new("file.save"));
        bar_gap(ui);
        button(ui, "print", "Print", CommandRef::new("file.print"));
        button(ui, "export", "Export as PDF", CommandRef::new("file.exportPdf"));
        button(ui, "spelling", "Spelling and Grammar", CommandRef::new("review.spelling"));
        bar_gap(ui);
        button(ui, "cut", "Cut", CommandRef::new("edit.cut"));
        button(ui, "copy", "Copy", CommandRef::new("edit.copy"));
        button(ui, "paste", "Paste", CommandRef::new("edit.paste"));
        bar_gap(ui);
        button(ui, "undo", "Undo", CommandRef::new("edit.undo"));
        button(ui, "redo", "Redo", CommandRef::new("edit.redo"));
        bar_gap(ui);
        button(ui, "link", "Insert Hyperlink", CommandRef::new("insert.link"));
        button(ui, "table", "Insert Table", CommandRef::new("insert.table"));
        button(ui, "picture", "Insert Picture", CommandRef::new("insert.picture"));
        button(ui, "equation", "Insert Equation", CommandRef::new("insert.equation"));
        bar_gap(ui);
        toggle(ui, "pilcrow", "Show/Hide ¶", CommandRef::new("view.marks"), marks);
        button(ui, "zoomOut", "Zoom Out", CommandRef::new("view.zoomOut"));
        button(ui, "zoomIn", "Zoom In", CommandRef::new("view.zoomIn"));
    });
}

/// The styles the style list offers: the document's quick styles, paragraph styles first.
fn style_entries(app: &WordApp) -> Vec<Entry<String>> {
    let sheet = &app.session.doc.styles;
    let mut quick: Vec<&wordcraft_doc::Style> =
        sheet.styles.iter().filter(|st| st.quick && !st.hidden && matches!(st.kind, wordcraft_doc::StyleKind::Paragraph)).collect();
    quick.sort_by_key(|st| st.priority.unwrap_or(u32::MAX));
    quick.into_iter().map(|st| Entry::new(st.id.clone(), tl!(st.name.as_str()).to_string())).collect()
}

fn formatting(ui: &mut Ui, app: &mut WordApp) {
    // Read directly, not as a command: every command consumes the engine's pending undo joins.
    let st = wordcraft_engine::cmd::format::cached_state(&app.session);
    let flag = |k: &str| st.get(k).and_then(Value::as_bool).unwrap_or(false);
    let style = st.get("style").and_then(Value::as_str).unwrap_or("Normal").to_string();
    let semantic = app.session.semantic;
    let mut entries = style_entries(app);
    // The paragraph's own style is always on the list, quick or not, so the box can show it.
    if !entries.iter().any(|e| e.value() == Some(&style)) {
        let name = st.get("styleName").and_then(Value::as_str).unwrap_or(style.as_str()).to_string();
        entries.push(Entry::new(style.clone(), name));
    }
    Row::new().gap(Gap::None).show(ui, |ui, _| {
        let picked = Select::new(tl!("Style").to_string(), Bind::given(style.clone()), &entries).id_salt("classicStyle").show(ui);
        if let Some(v) = picked.value()
            && *v != style
        {
            let _ = app.run("para.style", json!({"style": v}));
        }
        bar_gap(ui);
        // Under semantic editing Bold and Italic apply Strong and Emphasis: named for what they mean.
        let (bold_tip, italic_tip) = if semantic { ("Strong", "Emphasis") } else { ("Bold", "Italic") };
        toggle(ui, "bold", bold_tip, CommandRef::new("format.bold"), flag("bold"));
        toggle(ui, "italic", italic_tip, CommandRef::new("format.italic"), flag("italic"));
        button(ui, "markdownSource", "Inline Code", CommandRef::new("format.code"));
        if !semantic {
            toggle(ui, "underline", "Underline", CommandRef::new("format.underline"), flag("underline"));
            bar_gap(ui);
            for (icon, tip, id) in [
                ("alignLeft", "Align Left", "para.alignLeft"),
                ("alignCenter", "Center", "para.alignCenter"),
                ("alignRight", "Align Right", "para.alignRight"),
                ("justify", "Justify", "para.justify"),
            ] {
                button(ui, icon, tip, CommandRef::new(id));
            }
        }
        bar_gap(ui);
        button(ui, "numbering", "Numbering", CommandRef::new("para.numbering"));
        button(ui, "bullets", "Bullets", CommandRef::new("para.bullets"));
        button(ui, "outdent", "Decrease Indent", CommandRef::new("para.outdent"));
        button(ui, "indent", "Increase Indent", CommandRef::new("para.indent"));
        bar_gap(ui);
        button(ui, "footnote", "Insert Footnote", CommandRef::new("references.footnote"));
        button(ui, "citation", "Insert Citation", CommandRef::new("references.citation"));
        button(ui, "clear", "Clear Direct Formatting", CommandRef::new("format.clear"));
    });
}
