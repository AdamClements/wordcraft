//! The classic window (`ui.classicInterface`): a menu bar and two toolbars in place of the ribbon.
//!
//! The menus hold the everyday commands of a word processor and nothing more; everything else
//! stays reachable through the command search and the ribbon (Tools › Ribbon Interface). The
//! formatting toolbar leads with the style list: under semantic editing (`tools.semanticEditing`)
//! it offers styles, character styles, lists and notes, and no fonts, sizes or alignment.
//!
//! Every row and button is bound to a registered command, so the automation interface can do
//! everything this chrome does, and each takes its enabled, checked and shortcut state from it.

use craft::menu::{CommandRef, Item, Menu, MenuBar, MenuBarUi, MenuRole, Node};
use craft::theme::ControlSize;
use craft::ui::buttons::{IconButton, ToggleButton};
use craft::ui::contract::{Bind, Entry, Gap, Props as _, Show as _, ShowContainer as _, Tracked};
use craft::ui::display::Divider;
use craft::ui::layout_components::Row;
use craft::ui::pickers::Select;
use egui::Ui;
use serde_json::{Value, json};

use crate::WordApp;
use wordcraft_engine::cmd::manuscript::{self, HOUSES};
use wordcraft_engine::starters;

/// What the menus show checked, read before they are built.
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

/// A menu item running command `id`, labelled `label` (translated; mnemonics are assigned from it).
fn item(id: &str, label: &str) -> Node {
    Item::new(CommandRef::new(id), tl!(label).to_string()).english(label).into()
}

fn item_with(id: &str, params: Value, label: &str) -> Node {
    Item::new(CommandRef::with_params(id, params), tl!(label).to_string()).english(label).into()
}

fn checked(id: &str, label: &str, on: bool) -> Node {
    Item::new(CommandRef::new(id), tl!(label).to_string()).english(label).check(on).into()
}

fn submenu(label: &str, children: Vec<Node>) -> Node {
    Node::submenu(tl!(label).to_string(), children).english(label)
}

fn menu(title: &str, role: MenuRole, children: Vec<Node>) -> Menu {
    Menu::new(tl!(title).to_string(), children).english(title).role(role)
}

/// The classic menus (File, Edit, View, Insert, Format, Tools, Table, Window and Help) as a menu
/// model: drawn in the window by [`menu_bar`], and given to the Mac's own menu bar by the desktop
/// app, where the application menu holds About and Quit instead.
pub fn menu_model(app: &WordApp) -> MenuBar {
    use wordcraft_layout::ViewMode;
    let m = Marks::of(app);
    let mac = cfg!(target_os = "macos");
    let sep = || Node::Separator;
    // File › New from Template: the starter documents by group.
    let starters = starters::CATEGORIES
        .iter()
        .map(|cat| {
            let rows = starters::all()
                .iter()
                .filter(|st| st.category == *cat)
                .map(|st| item_with("file.new", json!({"template": st.id}), st.name))
                .collect();
            submenu(cat, rows)
        })
        .collect();
    // Format › House Style: each house for this document, then the default for new ones.
    let current = manuscript::current(&app.session.doc).map(|h| h.id);
    let mut houses: Vec<Node> = HOUSES
        .iter()
        .map(|h| {
            Item::new(CommandRef::with_params("design.house", json!({"name": h.id})), tl!(h.name).to_string())
                .english(h.name)
                .radio(current == Some(h.id))
                .into()
        })
        .collect();
    let default = app.session.prefs.manuscript.then(|| app.session.prefs.house.as_deref().unwrap_or("article"));
    houses.push(Node::Separator);
    houses.push(submenu(
        "Default for New Documents",
        HOUSES
            .iter()
            .map(|h| {
                Item::new(CommandRef::with_params("design.house", json!({"name": h.id, "default": true})), tl!(h.name).to_string())
                    .english(h.name)
                    .radio(default == Some(h.id))
                    .into()
            })
            .collect(),
    ));
    let mut file = vec![
        item("file.new", "New"),
        submenu("New from Template", starters),
        item("file.open", "Open…"),
        item("file.closeDocument", "Close"),
        sep(),
        item("file.save", "Save"),
        item("file.saveAs", "Save As…"),
        item("file.exportPdf", "Export as PDF…"),
        sep(),
        item("layout.pageSetup", "Page Setup…"),
        item("file.print", "Print…"),
        sep(),
        item("file.properties", "Properties"),
    ];
    if !mac {
        file.extend([sep(), item("file.close", "Exit")]);
    }
    let mut format = vec![
        item("styles.pane", "Style…"),
        item("styles.manage", "Manage Styles…"),
        item("styles.updateToMatch", "Update Style to Match"),
        sep(),
        item("para.bodyText", "Body Text"),
        submenu(
            "Heading",
            vec![
                item("para.heading1", "Heading 1"),
                item("para.heading2", "Heading 2"),
                item("para.heading3", "Heading 3"),
                item("para.heading4", "Heading 4"),
            ],
        ),
        item("para.quote", "Quote"),
        item("para.codeBlock", "Code Block"),
        item("format.code", "Inline Code"),
        sep(),
        item("para.bullets", "Bullets"),
        item("para.numbering", "Numbering"),
        item("layout.columns", "Columns…"),
        sep(),
        item("format.clear", "Clear Direct Formatting"),
        submenu("House Style", houses),
    ];
    // Direct formatting has no place under semantic editing: its dialogs go with it.
    if !m.semantic {
        format.extend([sep(), item("format.fontDialog", "Font…"), item("para.dialog", "Paragraph…")]);
    }
    let mut help = vec![item("tools.search", "Search Commands…")];
    if !mac {
        help.push(item_with("ui.dialog", json!({"name": "about"}), "About"));
    }
    MenuBar::new(vec![
        menu("File", MenuRole::File, file),
        menu(
            "Edit",
            MenuRole::Edit,
            vec![
                item("edit.undo", "Undo"),
                item("edit.redo", "Redo"),
                sep(),
                item("edit.cut", "Cut"),
                item("edit.copy", "Copy"),
                item("edit.paste", "Paste"),
                item("edit.pasteText", "Paste Text Only"),
                sep(),
                item("select.all", "Select All"),
                sep(),
                item("edit.find", "Find…"),
                item("edit.replace", "Replace…"),
                item("edit.goto", "Go To…"),
            ],
        ),
        menu(
            "View",
            MenuRole::View,
            vec![
                checked("view.draft", "Normal", m.mode == ViewMode::Draft),
                checked("view.printLayout", "Page Layout", m.mode == ViewMode::Print),
                checked("view.outline", "Outline", m.mode == ViewMode::Outline),
                sep(),
                checked("view.ruler", "Ruler", m.ruler),
                checked("view.navigationPane", "Document Map", m.nav),
                checked("view.stylesPane", "Styles Pane", m.styles_pane),
                checked("view.marks", "Show ¶", m.marks),
                sep(),
                item("insert.editHeader", "Header and Footer"),
                item("references.notes", "Footnotes"),
                sep(),
                item("view.fullScreenView", "Full Screen"),
                item("view.zoomIn", "Zoom In"),
                item("view.zoomOut", "Zoom Out"),
                item("view.pageWidth", "Page Width"),
            ],
        ),
        menu(
            "Insert",
            MenuRole::Other,
            vec![
                item("insert.pageBreak", "Break"),
                item_with("insert.pageNumber", json!({"position": "bottom", "align": "center"}), "Page Numbers"),
                item("insert.dateTime", "Date and Time…"),
                item("insert.symbol", "Symbol…"),
                sep(),
                item("references.footnote", "Footnote"),
                item("references.caption", "Caption…"),
                item("insert.crossReference", "Cross-reference…"),
                item("references.toc", "Table of Contents"),
                item("references.citation", "Citation…"),
                item("references.bibliography", "Bibliography"),
                sep(),
                item("insert.picture", "Picture…"),
                item("insert.equation", "Equation"),
                item("insert.link", "Hyperlink…"),
                item("insert.bookmark", "Bookmark…"),
                sep(),
                item("insert.textFromFile", "File…"),
            ],
        ),
        menu("Format", MenuRole::Other, format),
        menu(
            "Tools",
            MenuRole::Other,
            vec![
                item("review.spelling", "Spelling and Grammar…"),
                item("review.language", "Language…"),
                item("review.wordCount", "Word Count…"),
                item("review.thesaurus", "Thesaurus…"),
                item("layout.hyphenation", "Hyphenation…"),
                sep(),
                checked("review.trackChanges", "Track Changes", m.track),
                item("review.newComment", "New Comment"),
                sep(),
                checked("tools.semanticEditing", "Semantic Editing", m.semantic),
                item("tools.autocorrect", "AutoCorrect…"),
                item_with("ui.classicInterface", json!({"value": false}), "Ribbon Interface"),
                sep(),
                item("file.options", "Options…"),
            ],
        ),
        menu(
            "Table",
            MenuRole::Other,
            vec![
                item("insert.table", "Insert Table…"),
                submenu(
                    "Insert Rows and Columns",
                    vec![
                        item("table.insertRowAbove", "Rows Above"),
                        item("table.insertRowBelow", "Rows Below"),
                        item("table.insertColumnLeft", "Columns to the Left"),
                        item("table.insertColumnRight", "Columns to the Right"),
                    ],
                ),
                submenu("Delete", vec![item("table.deleteRow", "Rows"), item("table.deleteColumn", "Columns"), item("table.deleteTable", "Table")]),
                sep(),
                item("table.merge", "Merge Cells"),
                item("table.split", "Split Cells…"),
                item("table.selectTable", "Select Table"),
                sep(),
                item("table.repeatHeader", "Heading Rows Repeat"),
                item("table.fromText", "Convert Text to Table…"),
                item("table.toText", "Convert Table to Text…"),
                item("table.sort", "Sort…"),
                item("table.formula", "Formula…"),
            ],
        ),
        menu(
            "Window",
            MenuRole::Window,
            vec![
                item("view.newWindow", "New Window"),
                item("view.arrangeAll", "Arrange All"),
                item("view.split", "Split"),
                item("view.switchWindows", "Switch Windows"),
            ],
        ),
        menu("Help", MenuRole::Help, help),
    ])
}

/// The menu bar in the window. On the Mac the menus are in the system's menu bar instead
/// ([`menu_model`]), and this draws nothing.
pub(crate) fn menu_bar(ui: &mut Ui, app: &mut WordApp) {
    let bar = Tracked::new(menu_model(app));
    MenuBarUi::new(&bar).show(ui);
}

/// A toolbar button bound to command `id`, its icon alone, named and tipped `tip`.
fn button(ui: &mut Ui, icon: &'static str, tip: &str, command: CommandRef) {
    IconButton::command(crate::icons::spec(icon), command).label(tl!(tip).to_string()).tooltip(tl!(tip).to_string()).size(ControlSize::Md).show(ui);
}

/// A toolbar button that stays down while its state holds.
fn toggle(ui: &mut Ui, icon: &'static str, tip: &str, command: CommandRef, on: bool) {
    ToggleButton::command(command)
        .icon(crate::icons::spec(icon))
        .icon_only()
        .selected(on)
        .tooltip(tl!(tip).to_string())
        .size(ControlSize::Md)
        .show(ui);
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
        let picked =
            Select::new(tl!("Style").to_string(), Bind::given(style.clone()), &entries).id_salt("classicStyle").size(ControlSize::Md).show(ui);
        if let Some(v) = picked.value()
            && *v != style
        {
            let _ = app.run("para.style", json!({"style": v}));
        }
        // The house style: the whole document's look, chosen at once.
        let houses: Vec<Entry<String>> = HOUSES.iter().map(|h| Entry::new(h.id.to_string(), tl!(h.name).to_string())).collect();
        let current = manuscript::current(&app.session.doc).map(|h| h.id.to_string()).unwrap_or_default();
        let picked = Select::new(tl!("House Style").to_string(), Bind::given(current.clone()), &houses)
            .id_salt("classicHouse")
            .size(ControlSize::Md)
            .tooltip(tl!("House Style: the look of the whole document").to_string())
            .show(ui);
        if let Some(v) = picked.value()
            && *v != current
        {
            let _ = app.run("design.house", json!({"name": v}));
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
