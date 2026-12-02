//! Manuscript defaults and semantic editing: a quiet, book-like style set for writing with styles
//! alone, in the manner of a typeset article: one serif face, justified and hyphenated text,
//! indented paragraphs with no space between them, numbered section headings, a centred title
//! block and generous margins.
//!
//! Style names follow the ones document converters use for the same roles (First Paragraph,
//! Author, Date, Abstract, Source Code, Verbatim Char), so a document written here converts to
//! and from Markdown and LaTeX with its structure intact.

use serde_json::{Value, json};
use std::sync::Arc;
use wordcraft_doc::numbering::{Level, LevelSuffix};
use wordcraft_doc::props::{LineSpacing, NumRef};
use wordcraft_doc::section::NumFormat;
use wordcraft_doc::{Align, CharProps, Document, ParaProps, Style, StyleKind};

use super::sel_result;
use crate::{CmdResult, CommandSpec, Session, p};

/// The text face: an open revival of the classic typesetting face.
pub const SERIF: &str = "Latin Modern Roman";
/// Its typewriter companion, for code.
pub const MONO: &str = "Latin Modern Mono";
/// Body size, points.
const BODY: f32 = 11.0;
/// Paragraph indent, points: one and a half ems.
const PARINDENT: f32 = 16.5;
/// The measure, points: about 66 characters of the body face.
const MEASURE: f32 = 360.0;
/// How far the text of a numbered heading stands from the margin, by level: its number and a quad.
const HANG: [f32; 3] = [22.0, 28.0, 34.0];
/// The name of the heading numbering's list definition, so applying the defaults again reuses it.
const SECTIONS: &str = "Manuscript Sections";
/// The styles the style list offers, in order: everything else stays defined but out of the way.
pub const QUICK: &[&str] = &[
    "Normal",
    "FirstParagraph",
    "Title",
    "Author",
    "Date",
    "Abstract",
    "Heading1",
    "Heading2",
    "Heading3",
    "Heading4",
    "Quote",
    "SourceCode",
    "Caption",
    "Emphasis",
    "Strong",
    "VerbatimChar",
];

pub fn specs() -> Vec<CommandSpec> {
    vec![
        CommandSpec::new("design.manuscript", "Manuscript Defaults", "Design › Document Formatting", manuscript).params(
            r#"{"pageNumbers"?: bool (default true: a centred page number in the footer)} → the document's styles, margins and hyphenation set for writing with styles"#,
        ),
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

/// Give the paragraphs at the selection style `id`, defining it first from the manuscript
/// defaults when the document has no such style.
fn apply_style(s: &mut Session, id: &str) -> CmdResult {
    ensure_style(&mut s.doc, id);
    match s.registry.get("para.style") {
        Some(spec) => (spec.run)(s, &json!({"style": id})),
        None => Err(crate::CmdError::Unknown("para.style".into())),
    }
}

/// Add the manuscript's definition of style `id` to `doc` when it has none (a code style in a
/// document that didn't start from the manuscript defaults). Headings and built-in styles are
/// left to the built-in sheet.
pub(crate) fn ensure_style(doc: &mut Document, id: &str) {
    if doc.styles.get(id).is_some() || id.starts_with("Heading") {
        return;
    }
    if let Some(style) = styles(0).into_iter().find(|st| st.id == id) {
        Arc::make_mut(&mut doc.styles).styles.push(style);
    }
}

fn manuscript(s: &mut Session, v: &Value) -> CmdResult {
    apply(&mut s.doc)?;
    if p::bool(v, "pageNumbers").unwrap_or(true)
        && let Some(spec) = s.registry.get("insert.pageNumber")
    {
        (spec.run)(s, &json!({"position": "bottom", "align": "center"}))?;
    }
    sel_result(s)
}

/// Set `doc`'s styles, margins and hyphenation to the manuscript defaults. Styles the defaults
/// don't name keep their definitions; the named ones are replaced whole.
pub fn apply(doc: &mut Document) -> Result<(), crate::CmdError> {
    let num = section_numbering(doc)?;
    doc.settings.major_font = SERIF.into();
    doc.settings.minor_font = SERIF.into();
    doc.settings.auto_hyphenation = true;
    doc.settings.hyphenation_zone = 18.0;
    doc.settings.consecutive_hyphen_limit = 2;
    let sheet = Arc::make_mut(&mut doc.styles);
    sheet.default_chr.font = Some(SERIF.into());
    sheet.default_chr.size = Some(BODY);
    sheet.default_chr.size_cs = Some(BODY);
    sheet.default_para = ParaProps {
        space_before: Some(0.0),
        space_after: Some(0.0),
        line_spacing: Some(LineSpacing::Multiple(1.0)),
        widow_control: Some(true),
        ..ParaProps::default()
    };
    sheet.default_para_present = true;
    for style in styles(num) {
        match sheet.styles.iter_mut().find(|x| x.id == style.id) {
            Some(old) => {
                let (default, locked) = (old.default, old.locked);
                *old = Style { default, locked, ..style };
            }
            None => sheet.styles.push(style),
        }
    }
    // Fonts and colours set by other styles would show through: the manuscript has one face, in black.
    for st in &mut sheet.styles {
        st.quick = QUICK.contains(&st.id.as_str());
        if !QUICK.contains(&st.id.as_str()) {
            st.chr.color = None;
            if st.chr.font.as_deref().is_some_and(|f| f != MONO) {
                st.chr.font = None;
            }
        }
    }
    for (rank, id) in QUICK.iter().enumerate() {
        if let Some(st) = sheet.styles.iter_mut().find(|x| x.id == *id) {
            st.priority = Some(rank as u32);
        }
    }
    let blocks: Vec<usize> = doc.sections().iter().map(|(i, _)| *i).collect();
    for block in blocks {
        margins(doc.section_mut(block));
    }
    margins(&mut doc.last_section);
    Ok(())
}

/// A measure of [`MEASURE`] (or the page less an inch a side, on a narrow page), centred, with a
/// deeper bottom margin for the page number.
fn margins(sect: &mut wordcraft_doc::SectionProps) {
    let width = if sect.landscape { sect.page_w.max(sect.page_h) } else { sect.page_w.min(sect.page_h) };
    let side = ((width - MEASURE) / 2.0).max(72.0);
    sect.margin_left = side;
    sect.margin_right = side;
    sect.margin_top = 100.0;
    sect.margin_bottom = 110.0;
    sect.footer = 64.0;
}

/// The list definition that numbers headings 1, 1.1, 1.1.1: the document's own from an earlier
/// application, or a new one. Returns its `num` id.
fn section_numbering(doc: &mut Document) -> Result<u32, crate::CmdError> {
    let numbering = Arc::make_mut(&mut doc.numbering);
    let existing = numbering
        .abstracts
        .iter()
        .find(|a| a.name.as_deref() == Some(SECTIONS))
        .and_then(|a| numbering.nums.iter().find(|n| n.abstract_id == a.id))
        .map(|n| n.id);
    if let Some(id) = existing {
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
    numbering.try_add_levels(Some(SECTIONS.into()), levels).map_err(|e| crate::CmdError::Failed(e.to_string()))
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
        builtin: matches!(id, "Normal" | "Title" | "Quote" | "Caption") || id.starts_with("Heading"),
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

fn bold(size: f32) -> CharProps {
    CharProps { bold: Some(true), bold_cs: Some(true), ..sized(size) }
}

fn styles(num: u32) -> Vec<Style> {
    let heading = |n: u8, size: f32, before: f32, after: f32| {
        let mut para = ParaProps { keep_next: Some(true), keep_lines: Some(true), outline_level: Some(n - 1), ..display(Align::Left, before, after) };
        if n <= 3 {
            para.numbering = Some(NumRef { num, level: n - 1 });
            // The number hangs at the margin and the text after it, as the level's indents do:
            // set here too, or Normal's paragraph indent would show through.
            let hang = HANG[usize::from(n - 1)];
            para.indent_left = Some(hang);
            para.indent_first = Some(-hang);
        }
        Style { linked: None, ..para_style(&format!("Heading{n}"), &format!("Heading {n}"), para, bold(size), Some("FirstParagraph")) }
    };
    let mono = |size: f32| CharProps { font: Some(MONO.into()), ..sized(size) };
    let mut out = vec![
        para_style(
            "Normal",
            "Normal",
            ParaProps { align: Some(Align::Justify), indent_first: Some(PARINDENT), ..ParaProps::default() },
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
        para_style("Title", "Title", display(Align::Center, 0.0, 12.0), sized(17.28), Some("Author")),
        para_style("Subtitle", "Subtitle", display(Align::Center, 0.0, 12.0), sized(12.0), Some("Author")),
        para_style("Author", "Author", display(Align::Center, 0.0, 6.0), sized(12.0), Some("Date")),
        para_style("Date", "Date", display(Align::Center, 0.0, 18.0), sized(12.0), Some("Abstract")),
        para_style(
            "Abstract",
            "Abstract",
            ParaProps { indent_left: Some(30.0), indent_right: Some(30.0), space_after: Some(12.0), ..ParaProps::default() },
            sized(10.0),
            Some("FirstParagraph"),
        ),
        heading(1, 14.4, 18.0, 9.0),
        heading(2, 12.0, 14.0, 6.0),
        heading(3, BODY, 12.0, 6.0),
        heading(4, BODY, 9.0, 3.0),
        para_style(
            "Quote",
            "Quote",
            ParaProps { indent_left: Some(30.0), indent_right: Some(30.0), ..display(Align::Justify, 6.0, 6.0) },
            CharProps::default(),
            Some("FirstParagraph"),
        ),
        para_style(
            "SourceCode",
            "Source Code",
            ParaProps { indent_left: Some(PARINDENT), contextual_spacing: Some(true), ..display(Align::Left, 6.0, 6.0) },
            mono(10.0),
            Some("FirstParagraph"),
        ),
        para_style("Caption", "Caption", display(Align::Center, 6.0, 12.0), sized(10.0), Some("FirstParagraph")),
        para_style("FootnoteText", "Footnote Text", ParaProps { indent_first: Some(0.0), ..ParaProps::default() }, sized(9.0), None),
        Style {
            id: "VerbatimChar".into(),
            name: "Verbatim Char".into(),
            kind: StyleKind::Character,
            based_on: Some("DefaultParagraphFont".into()),
            chr: CharProps { font: Some(MONO.into()), ..CharProps::default() },
            quick: true,
            ..Default::default()
        },
    ];
    for n in 5..=9 {
        out.push(heading(n, BODY, 6.0, 0.0));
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
