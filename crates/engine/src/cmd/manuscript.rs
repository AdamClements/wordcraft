//! House styles and semantic editing. A house style is a complete, quiet style set for writing
//! with styles alone: Article (a typeset paper: one serif face, justified and hyphenated,
//! indented paragraphs, numbered sections), Academic, Book, Technical Manual, Report, Memo,
//! Letter and Notes. Every house defines the same styles, so a document moves from one to
//! another without losing its structure: only the look changes.
//!
//! Style names follow the ones document converters use for the same roles (First Paragraph,
//! Author, Date, Abstract, Source Code, Verbatim Char), so a document written here converts to
//! and from Markdown and LaTeX with its structure intact.

use serde_json::{Value, json};
use std::sync::Arc;
use wordcraft_doc::numbering::{Level, LevelSuffix};
use wordcraft_doc::props::{Border, Borders, LineSpacing, NumRef, Rgb, TabAlign, TabLeader, TabStop};
use wordcraft_doc::section::NumFormat;
use wordcraft_doc::{Align, CharProps, Document, ParaProps, Style, StyleKind};

use super::sel_result;
use crate::{CmdResult, CommandSpec, Session, p};

/// The typeset-paper face: an open revival of the classic typesetting face.
pub const SERIF: &str = "Latin Modern Roman";
/// Its typewriter companion, for code.
pub const MONO: &str = "Latin Modern Mono";
/// The bundled faces every machine has.
const TEXT: &str = "Source Serif 4";
const SANS: &str = "Source Sans 3";
const UI_SANS: &str = "Inter";
const CODE: &str = "JetBrains Mono";
/// How far the text of a numbered heading stands from the margin, by level: its number and a quad.
const HANG: [f32; 3] = [22.0, 28.0, 34.0];
/// The names of the house list definitions, so applying a house again reuses them.
const SECTIONS: &str = "Manuscript Sections";
const BULLETS: &str = "House Bullets";
const NUMBERS: &str = "House Numbers";

/// The styles the style list offers, in order; a house adds its own after them.
pub const QUICK: &[&str] = &[
    "Normal",
    "FirstParagraph",
    "Title",
    "Subtitle",
    "Author",
    "Date",
    "Abstract",
    "Heading1",
    "Heading2",
    "Heading3",
    "Heading4",
    "ListBullet",
    "ListNumber",
    "Quote",
    "SourceCode",
    "Caption",
    "Emphasis",
    "Strong",
    "VerbatimChar",
];

/// How body paragraphs are told apart.
#[derive(Clone, Copy, PartialEq)]
enum Flow {
    /// By a first-line indent and no space between, as in a typeset book.
    Indented(f32),
    /// By space after each, flush left, as in business and technical writing.
    Spaced(f32),
}

/// One house style.
pub struct House {
    /// Its id, for `design.house`.
    pub id: &'static str,
    /// Its name in menus.
    pub name: &'static str,
    /// What it is for, one line.
    pub blurb: &'static str,
    text: &'static str,
    display: &'static str,
    mono: &'static str,
    size: f32,
    line: f32,
    /// A centred measure, points; `None` for one-inch margins.
    measure: Option<f32>,
    flow: Flow,
    justify: bool,
    hyphenate: bool,
    numbered: bool,
    /// Each top-level heading starts a page (chapters).
    chapters: bool,
    /// Top-level headings centred, as chapter openings in a novel.
    centred_chapters: bool,
    bold_headings: bool,
    /// Heading 1 to 4 sizes.
    headings: [f32; 4],
    title_align: Align,
    title_size: f32,
    /// Code set on a light tint.
    shaded_code: bool,
    /// The footer's page number: `Some("center" | "right")`, or none.
    folio: Option<&'static str>,
    /// Styles of its own the style list offers after [`QUICK`].
    extra: &'static [&'static str],
}

/// The house styles, in menu order.
pub const HOUSES: &[House] = &[
    House {
        id: "article",
        name: "Article",
        blurb: "A typeset paper: one serif face, justified and hyphenated, numbered sections",
        text: SERIF,
        display: SERIF,
        mono: MONO,
        size: 11.0,
        line: 1.0,
        measure: Some(360.0),
        flow: Flow::Indented(16.5),
        justify: true,
        hyphenate: true,
        numbered: true,
        chapters: false,
        centred_chapters: false,
        bold_headings: true,
        headings: [14.4, 12.0, 11.0, 11.0],
        title_align: Align::Center,
        title_size: 17.28,
        shaded_code: false,
        folio: Some("center"),
        extra: &[],
    },
    House {
        id: "academic",
        name: "Academic",
        blurb: "Thesis and dissertation: larger type, one-and-a-half spacing, chapters on new pages",
        text: SERIF,
        display: SERIF,
        mono: MONO,
        size: 12.0,
        line: 1.5,
        measure: None,
        flow: Flow::Indented(24.0),
        justify: true,
        hyphenate: true,
        numbered: true,
        chapters: true,
        centred_chapters: false,
        bold_headings: true,
        headings: [20.0, 14.4, 12.0, 12.0],
        title_align: Align::Center,
        title_size: 20.0,
        shaded_code: false,
        folio: Some("center"),
        extra: &[],
    },
    House {
        id: "book",
        name: "Book",
        blurb: "Fiction and long-form prose: indented paragraphs, centred chapter openings, scene breaks",
        text: TEXT,
        display: TEXT,
        mono: CODE,
        size: 11.0,
        line: 1.2,
        measure: Some(330.0),
        flow: Flow::Indented(14.0),
        justify: true,
        hyphenate: true,
        numbered: false,
        chapters: true,
        centred_chapters: true,
        bold_headings: false,
        headings: [20.0, 13.0, 11.0, 11.0],
        title_align: Align::Center,
        title_size: 26.0,
        shaded_code: false,
        folio: Some("center"),
        extra: &["SceneBreak"],
    },
    House {
        id: "manual",
        name: "Technical Manual",
        blurb: "Documentation: sans headings, numbered chapters, notes and warnings, shaded code",
        text: TEXT,
        display: SANS,
        mono: CODE,
        size: 10.5,
        line: 1.15,
        measure: None,
        flow: Flow::Spaced(6.0),
        justify: false,
        hyphenate: false,
        numbered: true,
        chapters: true,
        centred_chapters: false,
        bold_headings: true,
        headings: [22.0, 15.0, 12.0, 10.5],
        title_align: Align::Left,
        title_size: 30.0,
        shaded_code: true,
        folio: Some("right"),
        extra: &["Note", "Warning"],
    },
    House {
        id: "report",
        name: "Report",
        blurb: "Business and project reports: serif text, sans headings, numbered sections",
        text: TEXT,
        display: UI_SANS,
        mono: CODE,
        size: 11.0,
        line: 1.15,
        measure: None,
        flow: Flow::Spaced(8.0),
        justify: false,
        hyphenate: false,
        numbered: true,
        chapters: false,
        centred_chapters: false,
        bold_headings: true,
        headings: [16.0, 13.0, 11.0, 11.0],
        title_align: Align::Left,
        title_size: 26.0,
        shaded_code: true,
        folio: Some("right"),
        extra: &["Note"],
    },
    House {
        id: "memo",
        name: "Memo",
        blurb: "Short internal notes: one sans face, a To / From / Subject block, plain headings",
        text: SANS,
        display: SANS,
        mono: CODE,
        size: 11.0,
        line: 1.15,
        measure: None,
        flow: Flow::Spaced(8.0),
        justify: false,
        hyphenate: false,
        numbered: false,
        chapters: false,
        centred_chapters: false,
        bold_headings: true,
        headings: [13.0, 11.0, 11.0, 11.0],
        title_align: Align::Left,
        title_size: 24.0,
        shaded_code: true,
        folio: Some("right"),
        extra: &["MemoField"],
    },
    House {
        id: "letter",
        name: "Letter",
        blurb: "Correspondence: block paragraphs, no page numbers",
        text: TEXT,
        display: TEXT,
        mono: CODE,
        size: 11.0,
        line: 1.15,
        measure: None,
        flow: Flow::Spaced(10.0),
        justify: false,
        hyphenate: false,
        numbered: false,
        chapters: false,
        centred_chapters: false,
        bold_headings: true,
        headings: [13.0, 11.0, 11.0, 11.0],
        title_align: Align::Left,
        title_size: 18.0,
        shaded_code: false,
        folio: None,
        extra: &[],
    },
    House {
        id: "notes",
        name: "Notes",
        blurb: "Notes, posts and READMEs: a clean sans page, plain headings, shaded code",
        text: UI_SANS,
        display: UI_SANS,
        mono: CODE,
        size: 10.5,
        line: 1.35,
        measure: Some(430.0),
        flow: Flow::Spaced(8.0),
        justify: false,
        hyphenate: false,
        numbered: false,
        chapters: false,
        centred_chapters: false,
        bold_headings: true,
        headings: [20.0, 15.0, 12.0, 10.5],
        title_align: Align::Left,
        title_size: 26.0,
        shaded_code: true,
        folio: Some("center"),
        extra: &[],
    },
];

/// The custom document property that records a document's house style, so it is kept in the
/// file and shown when the document is opened again.
pub const HOUSE_PROPERTY: &str = "WordCraft House Style";

/// The house style `doc` was last set in, if any.
pub fn current(doc: &Document) -> Option<&'static House> {
    doc.custom_prop(HOUSE_PROPERTY).and_then(house)
}

/// The house with id `id`.
pub fn house(id: &str) -> Option<&'static House> {
    HOUSES.iter().find(|h| h.id == id)
}

fn article() -> &'static House {
    &HOUSES[0]
}

pub fn specs() -> Vec<CommandSpec> {
    vec![
        CommandSpec::new("design.house", "House Style", "Design › Document Formatting", house_cmd).params(
            r#"{"name": "article" | "academic" | "book" | "manual" | "report" | "memo" | "letter" | "notes", "pageNumbers"?: bool (default: the house's own), "default"?: bool (also use it for new blank documents)} → the document's styles, margins and hyphenation set to the house style"#,
        ),
        CommandSpec::new("design.houses", "House Styles", "Design › Document Formatting", |_, _| {
            Ok(json!(HOUSES.iter().map(|h| json!({"id": h.id, "name": h.name, "description": h.blurb})).collect::<Vec<_>>()))
        })
        .params(r#"{} → [{"id", "name", "description"}]"#)
        .pure(),
        CommandSpec::new("design.manuscript", "Manuscript Defaults", "Design › Document Formatting", |s, v| {
            let mut v = v.clone();
            if let Some(o) = v.as_object_mut() {
                o.insert("name".into(), json!("article"));
            } else {
                v = json!({"name": "article"});
            }
            house_cmd(s, &v)
        })
        .params(r#"{"pageNumbers"?: bool (default true)} → the Article house style (design.house)"#),
        // Keys for writing with styles: Mod+Alt+0 to 4 as the other document editors have them,
        // Q for a quote, K for a code block. Mod+Alt+1 to 3 are the heading commands' own.
        CommandSpec::new("para.bodyText", "Body Text", "Home › Styles", |s, _| apply_style(s, "Normal")).key("Mod+Alt+0"),
        CommandSpec::new("para.heading4", "Heading 4", "Home › Styles", |s, _| apply_style(s, "Heading4")).key("Mod+Alt+4"),
        CommandSpec::new("para.quote", "Quote", "Home › Styles", |s, _| apply_style(s, "Quote")).key("Mod+Alt+Q"),
        CommandSpec::new("para.codeBlock", "Code Block", "Home › Styles", |s, _| apply_style(s, "SourceCode")).key("Mod+Alt+K"),
        CommandSpec::new("format.code", "Inline Code", "Home › Styles", |s, _| {
            ensure_style(&mut s.doc, "VerbatimChar");
            crate::cmd::format::char_style(s, &json!({"style": "VerbatimChar", "toggle": true}))
        })
        .params(r#"{} → toggles the Verbatim Char (code) style on the selection; Mod+E under semantic editing"#),
        CommandSpec::new("tools.semanticEditing", "Semantic Editing", "Tools", |s, v| {
            s.semantic = p::bool(v, "on").unwrap_or(!s.semantic);
            s.prefs.semantic_editing = s.semantic;
            Ok(json!({"semantic": s.semantic}))
        })
        .params(r#"{"on"?: bool (omit to toggle)} → {"semantic": bool}. On: direct formatting is refused, Bold and Italic apply the Strong and Emphasis styles, and Paste takes the destination's styles"#)
        .pure(),
    ]
}

/// Give the paragraphs at the selection style `id`, defining it first from the Article house
/// when the document has no such style.
fn apply_style(s: &mut Session, id: &str) -> CmdResult {
    ensure_style(&mut s.doc, id);
    match s.registry.get("para.style") {
        Some(spec) => (spec.run)(s, &json!({"style": id})),
        None => Err(crate::CmdError::Unknown("para.style".into())),
    }
}

/// Add the Article house's definition of style `id` to `doc` when it has none (a code style in
/// a document that didn't start from a house style). Headings, lists and built-in styles are
/// left to the built-in sheet.
pub(crate) fn ensure_style(doc: &mut Document, id: &str) {
    if doc.styles.get(id).is_some() || id.starts_with("Heading") || id.starts_with("List") {
        return;
    }
    if let Some(style) = styles(article(), Lists::default()).into_iter().find(|st| st.id == id) {
        Arc::make_mut(&mut doc.styles).styles.push(style);
    }
}

fn house_cmd(s: &mut Session, v: &Value) -> CmdResult {
    let name = p::str(v, "name").unwrap_or("article");
    let house = house(name).ok_or_else(|| crate::CmdError::Params(format!("no house style {name:?}")))?;
    apply_house(&mut s.doc, house)?;
    let folio = match p::bool(v, "pageNumbers") {
        Some(false) => None,
        Some(true) => Some(house.folio.unwrap_or("center")),
        None => house.folio,
    };
    if let Some(align) = folio
        && let Some(spec) = s.registry.get("insert.pageNumber")
    {
        (spec.run)(s, &json!({"position": "bottom", "align": align}))?;
    }
    if p::bool(v, "default") == Some(true) {
        s.prefs.house = Some(house.id.into());
        s.prefs.manuscript = true;
    }
    sel_result(s)
}

/// Set `doc`'s styles, margins and hyphenation to the Article house.
pub fn apply(doc: &mut Document) -> Result<(), crate::CmdError> {
    apply_house(doc, article())
}

/// The list definitions a house's styles refer to.
#[derive(Clone, Copy, Default)]
struct Lists {
    sections: u32,
    bullets: u32,
    numbers: u32,
}

/// Set `doc`'s styles, margins and hyphenation to `house`. Styles the house doesn't name keep
/// their definitions; the named ones are replaced whole.
fn apply_house(doc: &mut Document, house: &House) -> Result<(), crate::CmdError> {
    let lists = Lists { sections: section_numbering(doc)?, bullets: list(doc, BULLETS, true)?, numbers: list(doc, NUMBERS, false)? };
    doc.settings.major_font = house.display.into();
    doc.settings.minor_font = house.text.into();
    doc.settings.auto_hyphenation = house.hyphenate;
    doc.settings.hyphenation_zone = 18.0;
    doc.settings.consecutive_hyphen_limit = 2;
    doc.set_custom_prop(HOUSE_PROPERTY, house.id);
    let sheet = Arc::make_mut(&mut doc.styles);
    sheet.default_chr.font = Some(house.text.into());
    sheet.default_chr.size = Some(house.size);
    sheet.default_chr.size_cs = Some(house.size);
    sheet.default_para = ParaProps {
        space_before: Some(0.0),
        space_after: Some(0.0),
        line_spacing: Some(LineSpacing::Multiple(house.line)),
        widow_control: Some(true),
        ..ParaProps::default()
    };
    sheet.default_para_present = true;
    for style in styles(house, lists) {
        match sheet.styles.iter_mut().find(|x| x.id == style.id) {
            Some(old) => {
                let (default, locked) = (old.default, old.locked);
                *old = Style { default, locked, ..style };
            }
            None => sheet.styles.push(style),
        }
    }
    let quick = |id: &str| QUICK.contains(&id) || house.extra.contains(&id);
    // Fonts and colours set by other styles would show through: a house has its own faces, in black.
    let faces = [house.text, house.display, house.mono, SERIF, MONO, TEXT, SANS, UI_SANS, CODE];
    for st in &mut sheet.styles {
        st.quick = quick(&st.id);
        if !st.quick {
            st.chr.color = None;
            if st.chr.font.as_deref().is_some_and(|f| !faces.contains(&f)) {
                st.chr.font = None;
            }
        }
    }
    for (rank, id) in QUICK.iter().chain(house.extra).enumerate() {
        if let Some(st) = sheet.styles.iter_mut().find(|x| x.id == *id) {
            st.priority = Some(rank as u32);
        }
    }
    let blocks: Vec<usize> = doc.sections().iter().map(|(i, _)| *i).collect();
    for block in blocks {
        margins(doc.section_mut(block), house);
    }
    margins(&mut doc.last_section, house);
    Ok(())
}

/// A centred measure (or the page less an inch a side, on a narrow page) with a deeper bottom
/// margin for the page number; or plain one-inch margins.
fn margins(sect: &mut wordcraft_doc::SectionProps, house: &House) {
    let width = if sect.landscape { sect.page_w.max(sect.page_h) } else { sect.page_w.min(sect.page_h) };
    match house.measure {
        Some(measure) => {
            let side = ((width - measure) / 2.0).max(72.0);
            sect.margin_left = side;
            sect.margin_right = side;
            sect.margin_top = 100.0;
            sect.margin_bottom = 110.0;
            sect.footer = 64.0;
        }
        None => {
            sect.margin_left = 72.0;
            sect.margin_right = 72.0;
            sect.margin_top = 72.0;
            sect.margin_bottom = 72.0;
            sect.footer = 36.0;
        }
    }
}

/// The list definition named `name`, if the document has one: its `num` id.
fn named_list(doc: &Document, name: &str) -> Option<u32> {
    let numbering = &doc.numbering;
    numbering
        .abstracts
        .iter()
        .find(|a| a.name.as_deref() == Some(name))
        .and_then(|a| numbering.nums.iter().find(|n| n.abstract_id == a.id))
        .map(|n| n.id)
}

/// The list definition that numbers headings 1, 1.1, 1.1.1: the document's own from an earlier
/// application, or a new one. Returns its `num` id.
fn section_numbering(doc: &mut Document) -> Result<u32, crate::CmdError> {
    if let Some(id) = named_list(doc, SECTIONS) {
        return Ok(id);
    }
    let levels = (0..9)
        .map(|i| {
            let text: String = (1..=i + 1).map(|k| format!("%{k}")).collect::<Vec<_>>().join(".");
            // The number hangs in the margin of its own text by a quad after its widest label.
            let hang = HANG.get(i).copied().unwrap_or(40.0);
            Level {
                format: if i < 3 { NumFormat::Decimal } else { NumFormat::None },
                text: if i < 3 { text } else { String::new() },
                indent: hang,
                hanging: hang,
                suffix: LevelSuffix::Tab,
                legal: true,
                style: (i < 3).then(|| format!("Heading{}", i + 1)),
                ..Level::default()
            }
        })
        .collect();
    Arc::make_mut(&mut doc.numbering).try_add_levels(Some(SECTIONS.into()), levels).map_err(|e| crate::CmdError::Failed(e.to_string()))
}

/// The bulleted or numbered list definition the List Bullet and List Number styles use.
fn list(doc: &mut Document, name: &str, bullets: bool) -> Result<u32, crate::CmdError> {
    if let Some(id) = named_list(doc, name) {
        return Ok(id);
    }
    let marks = ["•", "–", "◦"];
    let formats = [NumFormat::Decimal, NumFormat::LowerLetter, NumFormat::LowerRoman];
    let levels = (0..9)
        .map(|i| {
            let indent = 18.0 * (i as f32 + 1.0);
            Level {
                format: if bullets { NumFormat::Bullet } else { formats[i % 3] },
                text: if bullets { marks[i % 3].into() } else { format!("%{}.", i + 1) },
                indent,
                hanging: 18.0,
                suffix: LevelSuffix::Tab,
                style: (i == 0).then(|| if bullets { "ListBullet".into() } else { "ListNumber".into() }),
                ..Level::default()
            }
        })
        .collect();
    Arc::make_mut(&mut doc.numbering).try_add_levels(Some(name.into()), levels).map_err(|e| crate::CmdError::Failed(e.to_string()))
}

fn para_style(id: &str, name: &str, para: ParaProps, chr: CharProps, next: Option<&str>) -> Style {
    Style {
        id: id.into(),
        name: name.into(),
        kind: StyleKind::Paragraph,
        based_on: (id != "Normal").then(|| "Normal".into()),
        next: next.map(Into::into),
        para,
        chr,
        quick: true,
        builtin: matches!(id, "Normal" | "Title" | "Subtitle" | "Quote" | "Caption" | "ListBullet" | "ListNumber") || id.starts_with("Heading"),
        ..Default::default()
    }
}

/// Paragraph props for display text: no first-line indent, set flush or centred.
fn display(align: Align, before: f32, after: f32) -> ParaProps {
    ParaProps { align: Some(align), indent_first: Some(0.0), space_before: Some(before), space_after: Some(after), ..ParaProps::default() }
}

fn sized(size: f32) -> CharProps {
    CharProps { size: Some(size), size_cs: Some(size), ..CharProps::default() }
}

/// A callout: a rule down its left side, set in from the text, on a light tint.
fn callout(rule: Rgb, tint: Rgb, after: f32) -> ParaProps {
    let mut line = Border::single(3.0);
    line.color = Some(rule);
    line.space = 8.0;
    ParaProps {
        indent_left: Some(12.0),
        indent_first: Some(0.0),
        space_before: Some(6.0),
        space_after: Some(after.max(6.0)),
        borders: Some(Borders { left: Some(line), ..Borders::default() }),
        shading: Some(tint),
        ..ParaProps::default()
    }
}

fn styles(h: &House, lists: Lists) -> Vec<Style> {
    let body = h.size;
    let (indent, gap) = match h.flow {
        Flow::Indented(i) => (i, 0.0),
        Flow::Spaced(g) => (0.0, g),
    };
    let face = |size: f32| CharProps { font: (h.display != h.text).then(|| h.display.into()), ..sized(size) };
    let heading = |n: u8, size: f32, before: f32, after: f32| {
        let mut para = ParaProps { keep_next: Some(true), keep_lines: Some(true), outline_level: Some(n - 1), ..display(Align::Left, before, after) };
        if n <= 3 && h.numbered {
            para.numbering = Some(NumRef { num: lists.sections, level: n - 1 });
            // The number hangs at the margin and the text after it, as the level's indents do:
            // set here too, or Normal's paragraph indent would show through.
            let hang = HANG[usize::from(n - 1)];
            para.indent_left = Some(hang);
            para.indent_first = Some(-hang);
        } else {
            para.indent_left = Some(0.0);
        }
        if n == 1 && h.chapters {
            para.page_break_before = Some(true);
            para.space_before = Some(if h.centred_chapters { 96.0 } else { 36.0 });
            para.space_after = Some(if h.centred_chapters { 36.0 } else { 18.0 });
        }
        if n == 1 && h.centred_chapters {
            para.align = Some(Align::Center);
        }
        let mut chr = face(size);
        if h.bold_headings || n > 1 {
            chr.bold = Some(true);
            chr.bold_cs = Some(true);
        }
        Style { linked: None, ..para_style(&format!("Heading{n}"), &format!("Heading {n}"), para, chr, Some("FirstParagraph")) }
    };
    let mono = |size: f32| CharProps { font: Some(h.mono.into()), ..sized(size) };
    let flush = |a: Align| if h.title_align == Align::Center { Align::Center } else { a };
    let [h1, h2, h3, h4] = h.headings;
    let list_style = |id: &str, name: &str, num: u32| {
        para_style(
            id,
            name,
            ParaProps {
                numbering: Some(NumRef { num, level: 0 }),
                indent_left: Some(18.0),
                indent_first: Some(-18.0),
                align: Some(Align::Left),
                space_after: Some(gap.min(3.0)),
                contextual_spacing: Some(true),
                ..ParaProps::default()
            },
            CharProps::default(),
            Some(id),
        )
    };
    let mut code = ParaProps {
        indent_left: Some(if indent > 0.0 { indent } else { 0.0 }),
        contextual_spacing: Some(true),
        suppress_hyphens: Some(true),
        ..display(Align::Left, 6.0, 6.0)
    };
    if h.shaded_code {
        code.shading = Some(Rgb(0xF2, 0xF3, 0xF5));
        code.indent_left = Some(6.0);
        code.indent_right = Some(6.0);
    }
    let mut out = vec![
        para_style(
            "Normal",
            "Normal",
            ParaProps {
                align: Some(if h.justify { Align::Justify } else { Align::Left }),
                indent_first: Some(indent),
                space_after: Some(gap),
                ..ParaProps::default()
            },
            CharProps::default(),
            None,
        ),
        para_style(
            "FirstParagraph",
            "First Paragraph",
            ParaProps { indent_first: Some(0.0), ..ParaProps::default() },
            CharProps::default(),
            Some("Normal"),
        ),
        para_style(
            "Title",
            "Title",
            display(h.title_align, 0.0, 12.0),
            CharProps { bold: (h.display != h.text).then_some(true), ..face(h.title_size) },
            Some("Author"),
        ),
        para_style("Subtitle", "Subtitle", display(h.title_align, 0.0, 12.0), face(body + 2.0), Some("Author")),
        para_style("Author", "Author", display(h.title_align, 0.0, 4.0), sized(body + 1.0), Some("Date")),
        para_style("Date", "Date", display(h.title_align, 0.0, 18.0), sized(body + 1.0), Some("Abstract")),
        para_style(
            "Abstract",
            "Abstract",
            ParaProps {
                indent_left: Some(if h.title_align == Align::Center { 30.0 } else { 0.0 }),
                indent_right: Some(if h.title_align == Align::Center { 30.0 } else { 0.0 }),
                space_after: Some(12.0),
                indent_first: Some(0.0),
                ..ParaProps::default()
            },
            CharProps { italic: (h.title_align != Align::Center).then_some(true), ..sized(body - 1.0) },
            Some("FirstParagraph"),
        ),
        heading(1, h1, 18.0, 9.0),
        heading(2, h2, 14.0, 6.0),
        heading(3, h3, 12.0, 4.0),
        heading(4, h4, 9.0, 3.0),
        list_style("ListBullet", "List Bullet", lists.bullets),
        list_style("ListNumber", "List Number", lists.numbers),
        para_style(
            "Quote",
            "Quote",
            ParaProps { indent_left: Some(30.0), indent_right: Some(30.0), ..display(flush(Align::Left), 6.0, 6.0_f32.max(gap)) },
            CharProps { italic: (!h.justify).then_some(true), ..CharProps::default() },
            Some("FirstParagraph"),
        ),
        para_style("SourceCode", "Source Code", code, mono(body - 1.0), Some("FirstParagraph")),
        para_style("Caption", "Caption", display(flush(Align::Left), 6.0, 12.0), sized(body - 1.0), Some("FirstParagraph")),
        para_style("FootnoteText", "Footnote Text", ParaProps { indent_first: Some(0.0), ..ParaProps::default() }, sized(body - 2.0), None),
        para_style("SceneBreak", "Scene Break", display(Align::Center, 12.0, 12.0), CharProps::default(), Some("FirstParagraph")),
        para_style("Note", "Note", callout(Rgb(0x4A, 0x7B, 0xC4), Rgb(0xEE, 0xF3, 0xFB), gap), CharProps::default(), Some("FirstParagraph")),
        para_style("Warning", "Warning", callout(Rgb(0xC8, 0x8A, 0x12), Rgb(0xFD, 0xF5, 0xE6), gap), CharProps::default(), Some("FirstParagraph")),
        para_style(
            "MemoField",
            "Memo Field",
            ParaProps {
                indent_first: Some(0.0),
                space_after: Some(2.0),
                tabs: Some(vec![TabStop { pos: 72.0, align: TabAlign::Left, leader: TabLeader::None }]),
                ..ParaProps::default()
            },
            CharProps::default(),
            Some("MemoField"),
        ),
        Style {
            id: "VerbatimChar".into(),
            name: "Verbatim Char".into(),
            kind: StyleKind::Character,
            based_on: Some("DefaultParagraphFont".into()),
            chr: CharProps { font: Some(h.mono.into()), ..CharProps::default() },
            quick: true,
            ..Default::default()
        },
    ];
    for n in 5..=9 {
        out.push(heading(n, body, 6.0, 0.0));
    }
    out
}

#[cfg(test)]
mod tests {
    use crate::Session;
    use serde_json::json;
    use wordcraft_doc::props::Align;

    fn session() -> Session {
        let mut s = Session::new(wordcraft_doc::Document::new());
        s.run("text.insert", &json!({"text": "Some words"})).unwrap();
        s
    }

    #[test]
    fn manuscript_body_is_justified_indented_and_hyphenated() {
        let mut s = session();
        s.run("design.manuscript", &json!({})).unwrap();
        let normal = s.doc.styles.get("Normal").unwrap();
        assert_eq!(normal.para.align, Some(Align::Justify));
        assert!(normal.para.indent_first.unwrap_or(0.0) > 0.0);
        assert!(s.doc.settings.auto_hyphenation);
        // A narrower measure than the page's default margins leave.
        let sect = &s.doc.last_section;
        assert!(sect.page_w - sect.margin_left - sect.margin_right < 400.0);
    }

    #[test]
    fn applying_the_manuscript_twice_keeps_one_section_numbering() {
        let mut s = session();
        s.run("design.manuscript", &json!({})).unwrap();
        let lists = s.doc.numbering.abstracts.len();
        s.run("design.manuscript", &json!({})).unwrap();
        assert_eq!(s.doc.numbering.abstracts.len(), lists);
    }

    #[test]
    fn semantic_editing_refuses_direct_formatting_but_not_styles() {
        let mut s = session();
        s.run("tools.semanticEditing", &json!({"on": true})).unwrap();
        s.run("select.all", &json!({})).unwrap();
        assert!(s.run("format.font", &json!({"name": "Arial"})).is_err());
        assert!(s.run("para.alignRight", &json!({})).is_err());
        assert!(s.why_disabled("format.size").is_some());
        assert!(s.run("para.style", &json!({"style": "Heading1"})).is_ok());
        assert!(s.run("styles.modify", &json!({"style": "Heading1", "props": {"size": 20}})).is_ok() || s.registry.get("styles.modify").is_none());
    }

    #[test]
    fn semantic_bold_applies_and_removes_the_strong_style() {
        let mut s = session();
        s.run("tools.semanticEditing", &json!({"on": true})).unwrap();
        s.run("select.all", &json!({})).unwrap();
        assert!(s.why_disabled("format.bold").is_none());
        s.run("format.bold", &json!({})).unwrap();
        let styled = |s: &Session| s.doc.para_at(&s.sel.focus).unwrap().run_ranges().all(|(_, c)| c.style.as_deref() == Some("Strong"));
        assert!(styled(&s));
        s.run("format.bold", &json!({})).unwrap();
        assert!(!styled(&s));
    }

    #[test]
    fn switching_house_restyles_without_losing_structure() {
        let mut s = session();
        s.run("para.style", &json!({"style": "Heading1"})).unwrap();
        s.run("design.house", &json!({"name": "article"})).unwrap();
        let article = s.doc.styles.get("Heading1").unwrap().clone();
        assert!(article.para.numbering.is_some(), "the article numbers its sections");
        s.run("design.house", &json!({"name": "book"})).unwrap();
        let book = s.doc.styles.get("Heading1").unwrap();
        assert!(book.para.numbering.is_none(), "a novel's chapters are not numbered");
        assert_eq!(book.para.page_break_before, Some(true));
        assert_ne!(s.doc.styles.default_chr.font, Some(super::SERIF.into()));
        assert_eq!(s.doc.para_at(&s.sel.focus).unwrap().props.style.as_deref(), Some("Heading1"), "the paragraph keeps its role");
        assert_eq!(super::current(&s.doc).map(|h| h.id), Some("book"));
        assert!(s.run("design.house", &json!({"name": "nonsense"})).is_err());
    }

    #[test]
    fn house_styles_and_starters_work_under_semantic_editing() {
        let mut s = semantic();
        assert!(s.why_disabled("design.house").is_none());
        s.run("design.house", &json!({"name": "manual"})).unwrap();
        s.run("file.new", &json!({"template": "memo"})).unwrap();
        assert_eq!(super::current(&s.doc).map(|h| h.id), Some("memo"));
    }

    #[test]
    fn every_house_applies_and_its_own_styles_are_offered() {
        for house in super::HOUSES {
            let mut s = session();
            s.run("design.house", &json!({"name": house.id})).unwrap();
            for id in house.extra {
                assert!(s.doc.styles.get(id).is_some_and(|st| st.quick), "{}: {id}", house.id);
            }
        }
    }

    #[test]
    fn a_default_house_dresses_new_blank_documents() {
        let mut s = session();
        s.run("design.house", &json!({"name": "memo", "default": true})).unwrap();
        let doc = s.blank_document();
        assert_eq!(doc.styles.default_chr.font.as_deref(), Some("Source Sans 3"));
    }

    fn semantic() -> Session {
        let mut s = Session::new(wordcraft_doc::Document::new());
        s.run("design.manuscript", &json!({})).unwrap();
        s.run("tools.semanticEditing", &json!({"on": true})).unwrap();
        s
    }

    fn style_at(s: &Session) -> Option<String> {
        s.doc.para_at(&s.sel.focus).and_then(|p| p.props.style.clone())
    }

    #[test]
    fn markdown_block_marks_apply_their_styles() {
        for (marks, style) in [("# ", "Heading1"), ("### ", "Heading3"), ("> ", "Quote"), ("``` ", "SourceCode")] {
            let mut s = semantic();
            for c in marks.chars() {
                s.run("text.insert", &json!({"text": c.to_string()})).unwrap();
            }
            assert_eq!(style_at(&s).as_deref(), Some(style), "{marks:?}");
            assert_eq!(s.doc.para_at(&s.sel.focus).unwrap().text, "", "{marks:?} leaves no marks");
        }
    }

    #[test]
    fn markdown_inline_marks_apply_character_styles() {
        for (typed, inner, style) in [("*word*", "word", "Emphasis"), ("**word**", "word", "Strong"), ("`a.b()`", "a.b()", "VerbatimChar")] {
            let mut s = semantic();
            s.run("text.insert", &json!({"text": format!("see {typed}")})).unwrap();
            s.run("text.insert", &json!({"text": " "})).unwrap();
            let p = s.doc.para_at(&s.sel.focus).unwrap();
            assert_eq!(p.text, format!("see {inner} "), "{typed}");
            let styled: String = p.run_ranges().filter(|(_, c)| c.style.as_deref() == Some(style)).map(|(r, _)| p.text[r].to_string()).collect();
            assert_eq!(styled, inner, "{typed}");
            assert!(p.run_ranges().all(|(_, c)| c.bold.is_none() && c.italic.is_none()), "{typed}: no direct formatting");
        }
    }

    #[test]
    fn markdown_marks_stay_text_without_semantic_editing() {
        let mut s = Session::new(wordcraft_doc::Document::new());
        for c in "# ".chars() {
            s.run("text.insert", &json!({"text": c.to_string()})).unwrap();
        }
        assert_ne!(style_at(&s).as_deref(), Some("Heading1"));
    }

    #[test]
    fn style_keys_work_in_a_document_without_the_manuscript_styles() {
        let mut s = Session::new(wordcraft_doc::Document::new());
        s.run("tools.semanticEditing", &json!({"on": true})).unwrap();
        s.run("text.insert", &json!({"text": "let x = 1;"})).unwrap();
        s.run("para.codeBlock", &json!({})).unwrap();
        assert_eq!(style_at(&s).as_deref(), Some("SourceCode"));
        s.run("select.all", &json!({})).unwrap();
        // Center's key marks code under semantic editing.
        s.run("para.alignCenter", &json!({})).unwrap();
        let p = s.doc.para_at(&s.sel.focus).unwrap();
        assert!(p.run_ranges().all(|(_, c)| c.style.as_deref() == Some("VerbatimChar")));
    }
}
