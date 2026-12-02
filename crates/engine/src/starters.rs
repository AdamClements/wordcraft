//! Starter documents: a skeleton for each common kind of writing, set in a house style
//! ([`crate::cmd::manuscript::HOUSES`]) and written with styles alone, so the look comes from
//! the house and changing house restyles the whole document.
//!
//! The text is our own guidance for each kind of document. In it, `*text*` is Emphasis,
//! `**text**` Strong and `` `text` `` Verbatim Char, and `{date}` is today's date.

use serde_json::json;
use std::sync::Arc;
use wordcraft_doc::props::CharProps;
use wordcraft_doc::{Document, Paragraph, para_block};

use crate::Session;

/// One starter document.
pub struct Starter {
    /// Its id, for `file.new {"template": id}`.
    pub id: &'static str,
    /// Its name in the gallery.
    pub name: &'static str,
    /// Its group in the gallery and menus.
    pub category: &'static str,
    /// The house style it is set in.
    pub house: &'static str,
    /// Its paragraphs: style id and text.
    body: &'static [(&'static str, &'static str)],
}

/// The gallery's groups, in order.
pub const CATEGORIES: &[&str] = &["Writing", "Business", "Technical", "Personal"];

/// Every starter, in gallery order.
pub fn all() -> &'static [Starter] {
    STARTERS
}

/// The starter with id `id`.
pub fn get(id: &str) -> Option<&'static Starter> {
    STARTERS.iter().find(|s| s.id == id)
}

/// A new document from starter `id`, on the paper of `s`'s region and in the editing language.
pub fn document(s: &Session, id: &str) -> Option<Document> {
    let starter = get(id)?;
    // A plain page, not the default house: the starter's own house dresses it.
    let mut blank = crate::session::blank_document(&s.region());
    if let Some(lang) = s.prefs.default_language.as_ref().or(s.editing_lang.as_ref()) {
        Arc::make_mut(&mut blank.styles).default_chr.lang = Some(lang.clone());
    }
    let mut dressing = Session::new(blank);
    if let Err(e) = dressing.run("design.house", &json!({"name": starter.house})) {
        log::warn!("starter {id}: {e}");
        return None;
    }
    let mut doc = dressing.doc;
    let date = crate::cmd::insert::format_date("d MMMM yyyy");
    // `\n` in the text is a line break within the paragraph (an address).
    doc.body = starter.body.iter().map(|(style, text)| para_block(paragraph(style, &text.replace("{date}", &date)))).collect();
    Some(doc)
}

/// A paragraph of style `style` with `text`'s inline marks as character styles.
fn paragraph(style: &str, text: &str) -> Paragraph {
    let mut p = Paragraph::with_text("", CharProps::default()).styled(style);
    let mut rest = text;
    while !rest.is_empty() {
        let next = ["**", "*", "`"].iter().filter_map(|m| rest.find(m).map(|at| (at, *m))).min_by_key(|(at, m)| (*at, usize::MAX - m.len()));
        let Some((at, mark)) = next else {
            add(&mut p, rest, None);
            break;
        };
        let after = &rest[at + mark.len()..];
        // A mark counts only around text that starts and ends with a non-space, as in Markdown:
        // a scene break's `*  *  *` stays text.
        let end = after.find(mark).filter(|&end| {
            let inner = &after[..end];
            !inner.is_empty() && !inner.starts_with(char::is_whitespace) && !inner.ends_with(char::is_whitespace)
        });
        let Some(end) = end else {
            add(&mut p, &rest[..at + mark.len()], None);
            rest = after;
            continue;
        };
        add(&mut p, &rest[..at], None);
        let char_style = match mark {
            "**" => "Strong",
            "*" => "Emphasis",
            _ => "VerbatimChar",
        };
        add(&mut p, &after[..end], Some(char_style));
        rest = &after[end + mark.len()..];
    }
    p
}

fn add(p: &mut Paragraph, text: &str, style: Option<&str>) {
    if text.is_empty() {
        return;
    }
    let props = CharProps { style: style.map(Into::into), ..CharProps::default() };
    let at = p.len();
    let _ = p.insert_text(at, text, &props);
}

const STARTERS: &[Starter] = &[
    // ---- Writing ---------------------------------------------------------------------------
    Starter {
        id: "article",
        name: "Article",
        category: "Writing",
        house: "article",
        body: &[
            ("Title", "The Title of the Article"),
            ("Author", "Your Name"),
            ("Date", "{date}"),
            (
                "Abstract",
                "Say in four or five sentences what the article is about, what it finds, and why that matters. Readers decide from this paragraph whether to read on.",
            ),
            ("Heading1", "Introduction"),
            (
                "FirstParagraph",
                "Open with the question the article answers and why it is worth answering. Set out what is already known, and where that knowledge stops.",
            ),
            (
                "Normal",
                "Later paragraphs are indented and run on without space between them, as in a typeset paper. Use *Emphasis* for stress and **Strong** sparingly.",
            ),
            ("Heading1", "Method"),
            ("FirstParagraph", "Describe what you did in enough detail that someone else could do it again."),
            ("Heading2", "Materials"),
            ("FirstParagraph", "List the sources, data or tools, and where they came from."),
            ("Heading1", "Results"),
            ("FirstParagraph", "Report what you found, in the order that makes the argument clearest."),
            ("Heading1", "Discussion"),
            ("FirstParagraph", "Say what the results mean, what they do not show, and what should be asked next."),
            ("Heading1", "Conclusion"),
            ("FirstParagraph", "State the answer to the opening question in a sentence or two."),
        ],
    },
    Starter {
        id: "essay",
        name: "Essay",
        category: "Writing",
        house: "article",
        body: &[
            ("Title", "Essay Title"),
            ("Author", "Your Name"),
            ("Date", "{date}"),
            ("FirstParagraph", "Begin with the claim the essay will defend, put plainly enough that a reader could disagree with it."),
            (
                "Normal",
                "Each paragraph that follows should do one job: give a reason, weigh an objection, or bring in evidence. Its first sentence says which.",
            ),
            ("Normal", "Where you quote, let the quotation earn its place, and say afterwards what it shows."),
            ("Quote", "A quotation of more than a few lines stands apart from the text, as this one does."),
            ("FirstParagraph", "Close by returning to the claim, now with the reasons behind it, and say what follows from it."),
        ],
    },
    Starter {
        id: "thesis",
        name: "Thesis Chapter",
        category: "Writing",
        house: "academic",
        body: &[
            ("Heading1", "Literature Review"),
            ("FirstParagraph", "Introduce the chapter: what it covers, how it is organised, and how it serves the thesis as a whole."),
            ("Heading2", "The Field Before"),
            ("FirstParagraph", "Survey the established work, grouped by idea rather than by author."),
            ("Normal", "Each later paragraph is indented. Cite as you go, and keep your own voice in charge of the argument."),
            ("Heading2", "Recent Developments"),
            ("FirstParagraph", "Describe the newer work that changes the picture, and the debates still open."),
            ("Heading3", "A Narrower Question"),
            ("FirstParagraph", "Narrow to the question this thesis takes up."),
            ("Heading2", "The Gap"),
            ("FirstParagraph", "Say precisely what is not yet known, and how the following chapters address it."),
        ],
    },
    Starter {
        id: "novel",
        name: "Novel Chapter",
        category: "Writing",
        house: "book",
        body: &[
            ("Heading1", "One"),
            (
                "FirstParagraph",
                "The first paragraph of a chapter starts flush with the margin. Write the opening line you would want to read in a bookshop.",
            ),
            (
                "Normal",
                "Every paragraph after it is indented, and there is no space between them, as in a printed book. Hyphenation keeps the justified lines even.",
            ),
            ("Normal", "“Dialogue starts a new paragraph for each speaker,” she said."),
            ("SceneBreak", "*  *  *"),
            (
                "FirstParagraph",
                "After a scene break the text starts flush again. Use the Scene Break style for the ornament so it stays centred and spaced.",
            ),
            ("Heading1", "Two"),
            ("FirstParagraph", "Each chapter starts on a new page."),
        ],
    },
    Starter {
        id: "short-story",
        name: "Short Story",
        category: "Writing",
        house: "book",
        body: &[
            ("Title", "The Story’s Title"),
            ("Author", "Your Name"),
            ("FirstParagraph", "Start as late in the story as you can. The first paragraph is flush with the margin."),
            ("Normal", "The paragraphs that follow are indented, with no space between them."),
            ("SceneBreak", "*  *  *"),
            ("FirstParagraph", "A scene break marks a jump in time or place."),
        ],
    },
    Starter {
        id: "lecture-notes",
        name: "Lecture Notes",
        category: "Writing",
        house: "notes",
        body: &[
            ("Title", "Course — Lecture 1"),
            ("Date", "{date}"),
            ("Heading1", "Key ideas"),
            ("ListBullet", "The first idea, in a sentence"),
            ("ListBullet", "The second idea"),
            ("ListBullet", "The third idea"),
            ("Heading1", "Notes"),
            ("Normal", "Write the lecture up in your own words. Headings follow the lecture’s own parts."),
            ("Heading2", "Definitions"),
            ("Normal", "**Term** — what it means, and an example."),
            ("Heading1", "Questions to follow up"),
            ("ListNumber", "Something to ask about or read further"),
        ],
    },
    Starter {
        id: "blog-post",
        name: "Blog Post",
        category: "Writing",
        house: "notes",
        body: &[
            ("Title", "A Headline That Says What the Post Is About"),
            ("Subtitle", "A one-line standfirst that makes the reader want the rest"),
            ("Date", "{date}"),
            ("Normal", "Open with the point, or with the moment that led to it. Short paragraphs read best on a screen."),
            ("Heading2", "The first part"),
            ("Normal", "Use headings for readers who skim. Put `code` and commands in the code style."),
            ("SourceCode", "wordcraft --help"),
            ("Heading2", "What to take away"),
            ("ListBullet", "One thing the reader should remember"),
            ("ListBullet", "Another"),
        ],
    },
    // ---- Business --------------------------------------------------------------------------
    Starter {
        id: "memo",
        name: "Memo",
        category: "Business",
        house: "memo",
        body: &[
            ("Title", "Memo"),
            ("MemoField", "To:\tName, Team"),
            ("MemoField", "From:\tYour Name"),
            ("MemoField", "Date:\t{date}"),
            ("MemoField", "Subject:\tWhat this memo is about, in a few words"),
            ("Normal", ""),
            ("Normal", "Start with the conclusion or the request: what you want the reader to know or do, and by when."),
            ("Heading1", "Background"),
            ("Normal", "Give only the context the reader needs to act on the first paragraph."),
            ("Heading1", "Next steps"),
            ("ListNumber", "Who does what, by when"),
            ("ListNumber", "The next thing"),
        ],
    },
    Starter {
        id: "formal-letter",
        name: "Formal Letter",
        category: "Business",
        house: "letter",
        body: &[
            ("FirstParagraph", "Your Name\nYour Street\nTown  Postcode"),
            ("FirstParagraph", "{date}"),
            ("FirstParagraph", "Recipient Name\nTitle, Organisation\nStreet\nTown  Postcode"),
            ("FirstParagraph", "Dear Recipient,"),
            ("Normal", "Say in the first sentence why you are writing."),
            ("Normal", "Give the detail in short paragraphs, one subject each, and say plainly what you would like to happen next."),
            ("Normal", "Yours sincerely,"),
            ("Normal", "\n\nYour Name"),
        ],
    },
    Starter {
        id: "cover-letter",
        name: "Cover Letter",
        category: "Business",
        house: "letter",
        body: &[
            ("FirstParagraph", "Your Name · you@example.com · 01234 567890"),
            ("FirstParagraph", "{date}"),
            ("FirstParagraph", "Dear Hiring Manager,"),
            ("Normal", "Name the role and say in one sentence why you are the person for it."),
            ("Normal", "Pick two things you have done that match what the role needs, and say what came of them."),
            ("Normal", "Say why this organisation in particular, and that you would welcome the chance to talk."),
            ("Normal", "Yours sincerely,"),
            ("Normal", "\n\nYour Name"),
        ],
    },
    Starter {
        id: "business-report",
        name: "Report",
        category: "Business",
        house: "report",
        body: &[
            ("Title", "Report Title"),
            ("Subtitle", "For: Audience · Prepared by: Your Name · {date}"),
            ("Heading1", "Summary"),
            ("Normal", "The findings and recommendations in a paragraph, for the reader who reads nothing else."),
            ("Heading1", "Background"),
            ("Normal", "The question the report answers and why it was asked."),
            ("Heading1", "Findings"),
            ("Heading2", "First finding"),
            ("Normal", "The evidence, and what it shows."),
            ("Note", "**Note** — a caveat or an assumption the reader should keep in mind."),
            ("Heading2", "Second finding"),
            ("Normal", "The evidence, and what it shows."),
            ("Heading1", "Recommendations"),
            ("ListNumber", "What should be done, by whom"),
            ("ListNumber", "The next recommendation"),
        ],
    },
    Starter {
        id: "proposal",
        name: "Proposal",
        category: "Business",
        house: "report",
        body: &[
            ("Title", "Proposal: What You Propose"),
            ("Subtitle", "Prepared for: Client · {date}"),
            ("Heading1", "The problem"),
            ("Normal", "Describe the need in the reader’s own terms."),
            ("Heading1", "What we propose"),
            ("Normal", "The approach, and why it fits."),
            ("Heading1", "Deliverables"),
            ("ListBullet", "What the reader will receive"),
            ("ListBullet", "Another deliverable"),
            ("Heading1", "Timeline"),
            ("Normal", "The stages and when each ends."),
            ("Heading1", "Cost"),
            ("Normal", "The price, what it includes, and the terms."),
            ("Heading1", "Next steps"),
            ("Normal", "What the reader should do to go ahead."),
        ],
    },
    Starter {
        id: "minutes",
        name: "Meeting Minutes",
        category: "Business",
        house: "memo",
        body: &[
            ("Title", "Minutes"),
            ("MemoField", "Meeting:\tName of the meeting"),
            ("MemoField", "Date:\t{date}"),
            ("MemoField", "Present:\tNames"),
            ("MemoField", "Apologies:\tNames"),
            ("Normal", ""),
            ("Heading1", "1. Previous minutes"),
            ("Normal", "Agreed as a correct record."),
            ("Heading1", "2. First item"),
            ("Normal", "What was discussed and what was decided."),
            ("Heading1", "Actions"),
            ("ListBullet", "**Name** — the action, by date"),
            ("ListBullet", "**Name** — the action, by date"),
            ("Heading1", "Next meeting"),
            ("Normal", "Date, time and place."),
        ],
    },
    Starter {
        id: "agenda",
        name: "Agenda",
        category: "Business",
        house: "memo",
        body: &[
            ("Title", "Agenda"),
            ("MemoField", "Meeting:\tName of the meeting"),
            ("MemoField", "When:\t{date}, time"),
            ("MemoField", "Where:\tRoom or link"),
            ("Normal", ""),
            ("ListNumber", "Welcome and apologies"),
            ("ListNumber", "Minutes of the last meeting"),
            ("ListNumber", "First item — who leads, how long"),
            ("ListNumber", "Second item"),
            ("ListNumber", "Any other business"),
        ],
    },
    Starter {
        id: "press-release",
        name: "Press Release",
        category: "Business",
        house: "report",
        body: &[
            ("Subtitle", "FOR IMMEDIATE RELEASE"),
            ("Title", "Headline: Who Did What"),
            ("Normal", "**Town, {date}** — The first paragraph says who, what, when, where and why, in that order of importance."),
            ("Normal", "The second paragraph adds the detail a journalist needs to write the story."),
            ("Quote", "“A quotation from a named person, saying why it matters.”"),
            ("Heading2", "About the organisation"),
            ("Normal", "Two or three sentences on who you are."),
            ("Heading2", "Contact"),
            ("Normal", "Name · email · phone"),
        ],
    },
    // ---- Technical -------------------------------------------------------------------------
    Starter {
        id: "manual",
        name: "Technical Manual",
        category: "Technical",
        house: "manual",
        body: &[
            ("Title", "Product Name"),
            ("Subtitle", "User Manual · Version 1.0 · {date}"),
            ("Heading1", "Introduction"),
            ("Normal", "What the product does, who this manual is for, and what the reader should know first."),
            ("Heading2", "Conventions"),
            ("Normal", "Commands and file names are set like `this`. Menu paths read **File › Save**."),
            ("Note", "**Note** — supplementary information the reader can skip."),
            ("Warning", "**Warning** — something that can lose data or cause harm if ignored."),
            ("Heading1", "Getting started"),
            ("Heading2", "Installation"),
            ("ListNumber", "Download the installer."),
            ("ListNumber", "Run it and follow the prompts."),
            ("ListNumber", "Check the installation:"),
            ("SourceCode", "product --version"),
            ("Heading2", "First steps"),
            ("Normal", "A short walk through the most common task."),
            ("Heading1", "Reference"),
            ("Heading2", "Settings"),
            ("Normal", "Each setting, what it does and its default."),
            ("Heading1", "Troubleshooting"),
            ("Heading3", "The product does not start"),
            ("Normal", "The likely causes, most common first, and what to do about each."),
        ],
    },
    Starter {
        id: "how-to",
        name: "How-to Guide",
        category: "Technical",
        house: "manual",
        body: &[
            ("Title", "How to Do the Thing"),
            ("Abstract", "What the reader will have done by the end, and roughly how long it takes."),
            ("Heading2", "Before you start"),
            ("ListBullet", "What the reader needs"),
            ("ListBullet", "What they should already know"),
            ("Heading2", "Steps"),
            ("ListNumber", "Do the first thing."),
            ("ListNumber", "Do the second thing. Show any command:"),
            ("SourceCode", "command --option value"),
            ("ListNumber", "Check that it worked."),
            ("Note", "**Tip** — a shortcut or an alternative."),
            ("Heading2", "If something goes wrong"),
            ("Normal", "The common failure and its fix."),
        ],
    },
    Starter {
        id: "specification",
        name: "Specification",
        category: "Technical",
        house: "report",
        body: &[
            ("Title", "Specification: Feature Name"),
            ("Subtitle", "Status: Draft · Author: Your Name · {date}"),
            ("Heading1", "Summary"),
            ("Normal", "What is being specified, in one paragraph."),
            ("Heading1", "Motivation"),
            ("Normal", "The problem, and why it is worth solving now."),
            ("Heading1", "Requirements"),
            ("ListNumber", "The system **must** …"),
            ("ListNumber", "The system **should** …"),
            ("Heading1", "Design"),
            ("Heading2", "Overview"),
            ("Normal", "How it works."),
            ("Heading2", "Interface"),
            ("SourceCode", "fn example(input: Input) -> Output"),
            ("Heading1", "Alternatives considered"),
            ("Normal", "Other approaches and why they were not chosen."),
            ("Heading1", "Open questions"),
            ("ListBullet", "What is still to be decided"),
        ],
    },
    Starter {
        id: "readme",
        name: "README",
        category: "Technical",
        house: "notes",
        body: &[
            ("Title", "project-name"),
            ("Normal", "One sentence on what the project does and who it is for."),
            ("Heading2", "Install"),
            ("SourceCode", "package-manager install project-name"),
            ("Heading2", "Use"),
            ("Normal", "The smallest example that does something useful:"),
            ("SourceCode", "project-name input.txt"),
            ("Heading2", "Contributing"),
            ("Normal", "How to report a bug or propose a change."),
            ("Heading2", "Licence"),
            ("Normal", "The licence, by name."),
        ],
    },
    Starter {
        id: "release-notes",
        name: "Release Notes",
        category: "Technical",
        house: "notes",
        body: &[
            ("Title", "Version 1.1"),
            ("Date", "{date}"),
            ("Heading2", "New"),
            ("ListBullet", "**Feature** — what it lets people do"),
            ("Heading2", "Improved"),
            ("ListBullet", "What works better, and how"),
            ("Heading2", "Fixed"),
            ("ListBullet", "The problem people saw, now fixed"),
            ("Heading2", "Upgrading"),
            ("Normal", "Anything people must do when they upgrade."),
        ],
    },
    // ---- Personal --------------------------------------------------------------------------
    Starter {
        id: "notes",
        name: "Notes",
        category: "Personal",
        house: "notes",
        body: &[
            ("Title", "Notes"),
            ("Date", "{date}"),
            ("Normal", "Type `# ` for a heading, `* ` for a bullet, `> ` for a quote, and wrap words in `*` or `**` for emphasis and strong."),
            ("Heading2", "Section"),
            ("ListBullet", "A point"),
        ],
    },
    Starter {
        id: "journal",
        name: "Journal",
        category: "Personal",
        house: "book",
        body: &[("Heading2", "{date}"), ("FirstParagraph", "Write what happened, and what you made of it.")],
    },
    Starter {
        id: "recipe",
        name: "Recipe",
        category: "Personal",
        house: "notes",
        body: &[
            ("Title", "Recipe Name"),
            ("Subtitle", "Serves 4 · 45 minutes"),
            ("Normal", "A line on what the dish is and where it comes from."),
            ("Heading2", "Ingredients"),
            ("ListBullet", "200 g first ingredient"),
            ("ListBullet", "1 tbsp second ingredient"),
            ("Heading2", "Method"),
            ("ListNumber", "First step."),
            ("ListNumber", "Second step."),
            ("Note", "**Tip** — what makes the difference."),
        ],
    },
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_starter_builds_in_its_house_and_lays_out() {
        let s = Session::new(Document::new());
        for starter in all() {
            assert!(CATEGORIES.contains(&starter.category), "{}", starter.id);
            let doc = document(&s, starter.id).unwrap_or_else(|| panic!("{} builds", starter.id));
            for block in &doc.body {
                if let wordcraft_doc::Block::Para(p) = &**block
                    && let Some(style) = &p.props.style
                {
                    assert!(doc.styles.get(style).is_some(), "{}: style {style} is defined", starter.id);
                }
            }
            let l = wordcraft_layout::layout(&doc, &mut wordcraft_layout::LayoutCache::new(), &Default::default());
            assert!(!l.pages.is_empty(), "{}", starter.id);
        }
    }

    #[test]
    fn inline_marks_become_character_styles() {
        assert_eq!(paragraph("SceneBreak", "*  *  *").text, "*  *  *");
        let p = paragraph("Normal", "a *b* **c** `d` e");
        assert_eq!(p.text, "a b c d e");
        let styled: Vec<_> = p.run_ranges().filter_map(|(r, c)| c.style.clone().map(|st| (p.text[r].to_string(), st))).collect();
        assert_eq!(styled, [("b".into(), "Emphasis".to_string()), ("c".into(), "Strong".into()), ("d".into(), "VerbatimChar".into())]);
    }
}
