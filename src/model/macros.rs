//! `{{page.name}}` in the text: replaced by that front matter value, as plain text.
//! The name is a front matter key (`title`, `author`, `source.title`, anything the writer
//! put there). Spaces inside the braces are optional, as in Jekyll. Code is left alone so a
//! page can show a macro, and so is a macro with no value, so the writer sees what's missing.
//! Link addresses and image text are not touched.

use super::date::readable;
use super::slug::Slugger;
use super::{Block, FrontMatter, Item, Span, text_of};

/// The blocks with their macros replaced, and whether the text now places the author, date or
/// site itself, so the browser needn't draw a byline of its own. Heading anchors are made
/// again from the text the heading shows.
pub fn expand(blocks: Vec<Block>, front: &FrontMatter) -> (Vec<Block>, bool) {
    let mut expander = Expander { front, placed: false, slugger: Slugger::default() };
    let blocks = expander.blocks(blocks);
    (blocks, expander.placed)
}

struct Expander<'a> {
    front: &'a FrontMatter,
    placed: bool,
    slugger: Slugger,
}

impl Expander<'_> {
    fn blocks(&mut self, blocks: Vec<Block>) -> Vec<Block> {
        blocks.into_iter().map(|block| self.block(block)).collect()
    }

    fn block(&mut self, block: Block) -> Block {
        match block {
            Block::Heading { level, spans, .. } => {
                let spans = self.spans(spans);
                let slug = self.slugger.slug(&text_of(&spans));
                Block::Heading { level, spans, slug }
            }
            Block::Paragraph(spans) => Block::Paragraph(self.spans(spans)),
            Block::Quote(inner) => Block::Quote(self.blocks(inner)),
            Block::List { start, items } => Block::List {
                start,
                items: items
                    .into_iter()
                    .map(|item| Item { checked: item.checked, blocks: self.blocks(item.blocks) })
                    .collect(),
            },
            Block::Table { aligns, rows } => Block::Table {
                aligns,
                rows: rows.into_iter().map(|row| row.into_iter().map(|cell| self.spans(cell)).collect()).collect(),
            },
            other => other,
        }
    }

    fn spans(&mut self, spans: Vec<Span>) -> Vec<Span> {
        spans
            .into_iter()
            .map(|span| if span.style.code { span } else { Span { text: self.text(&span.text), ..span } })
            .collect()
    }

    fn text(&mut self, text: &str) -> String {
        let mut out = String::with_capacity(text.len());
        let mut rest = text;
        while let Some(open) = rest.find("{{") {
            let (before, here) = rest.split_at(open);
            out.push_str(before);
            match macro_at(here).and_then(|(name, length)| Some((self.value(name)?, name, length))) {
                Some((value, name, length)) => {
                    out.push_str(&value);
                    self.placed |= places_byline(name);
                    rest = &here[length..];
                }
                None => {
                    out.push('{');
                    rest = &here[1..];
                }
            }
        }
        out.push_str(rest);
        out
    }

    fn value(&self, name: &str) -> Option<String> {
        let value = self.front.values.get(name)?;
        Some(if name == "pubDate" { readable(value).unwrap_or_else(|| value.clone()) } else { value.clone() })
    }
}

/// The name and length of the macro `{{ page.name }}` at the start of `text`.
fn macro_at(text: &str) -> Option<(&str, usize)> {
    let inside = text.strip_prefix("{{")?;
    let after_space = inside.trim_start_matches([' ', '\t']);
    let named = after_space.strip_prefix("page.")?;
    let end = named.find(|c: char| !(c.is_ascii_alphanumeric() || matches!(c, '_' | '.'))).unwrap_or(named.len());
    let (name, tail) = named.split_at(end);
    let closed = tail.trim_start_matches([' ', '\t']).strip_prefix("}}")?;
    (!name.is_empty()).then_some((name, text.len() - closed.len()))
}

/// The author, the date and the site are what the byline is made of.
fn places_byline(name: &str) -> bool {
    matches!(name, "author" | "pubDate" | "source") || name.starts_with("source.")
}

#[cfg(test)]
mod tests {
    use crate::model::{Block, Document, Item, parse, text_of};

    fn post(front: &str, body: &str) -> Document {
        parse(&format!("---\n{front}\n---\n{body}"))
    }

    fn first_text(document: &Document) -> String {
        match &document.blocks[0] {
            Block::Paragraph(spans) | Block::Heading { spans, .. } => text_of(spans),
            other => panic!("{other:?}"),
        }
    }

    #[test]
    fn a_macro_is_replaced_by_its_value() {
        let document = post("title: My Post\nmood: calm", "{{page.title}} is {{page.mood}}.");
        assert_eq!(first_text(&document), "My Post is calm.");
    }

    #[test]
    fn spaces_inside_the_braces_are_optional() {
        let document = post("title: T", "{{ page.title }}|{{page.title }}|{{  page.title}}");
        assert_eq!(first_text(&document), "T|T|T");
    }

    #[test]
    fn a_nested_name_uses_a_dot() {
        let document = post("source:\n  title: Scripting News", "From {{page.source.title}}");
        assert_eq!(first_text(&document), "From Scripting News");
    }

    #[test]
    fn the_date_reads_as_it_does_in_the_byline() {
        let document = post("pubDate: Sun, 31 Mar 2024 16:17:30 GMT", "On {{page.pubDate}}.");
        assert_eq!(first_text(&document), "On 31 March 2024.");
        let odd = post("pubDate: last Tuesday-ish", "On {{page.pubDate}}.");
        assert_eq!(first_text(&odd), "On last Tuesday-ish.");
    }

    #[test]
    fn a_macro_with_no_value_is_left_as_written() {
        let document = post("title: T", "{{page.nothing}} and {{page.title}} and {{other.title}} and {{page.}}");
        assert_eq!(first_text(&document), "{{page.nothing}} and T and {{other.title}} and {{page.}}");
    }

    #[test]
    fn code_is_left_alone() {
        let document = post("title: T", "`{{page.title}}`\n\n```\n{{page.title}}\n```\n");
        match &document.blocks[..] {
            [Block::Paragraph(spans), Block::Code { text, .. }] => {
                assert_eq!(text_of(spans), "{{page.title}}");
                assert_eq!(text.trim_end(), "{{page.title}}");
            }
            other => panic!("{other:?}"),
        }
    }

    #[test]
    fn a_value_is_text_and_never_markdown() {
        let document = post("title: \"*not* [a](link) <b>x</b>\"", "{{page.title}}");
        match &document.blocks[0] {
            Block::Paragraph(spans) => {
                assert_eq!(text_of(spans), "*not* [a](link) <b>x</b>");
                assert!(spans.iter().all(|span| span.link.is_none() && !span.style.emphasis));
            }
            other => panic!("{other:?}"),
        }
    }

    #[test]
    fn it_works_in_link_text_but_not_in_the_address() {
        let document = post("title: T", "[{{page.title}}](https://example.com/{{page.title}})");
        match &document.blocks[0] {
            Block::Paragraph(spans) => {
                assert_eq!(text_of(spans), "T");
                assert!(spans[0].link.as_deref().is_some_and(|link| link.contains("page.title")));
            }
            other => panic!("{other:?}"),
        }
    }

    #[test]
    fn it_works_inside_quotes_lists_and_tables() {
        let document = post("title: T", "> {{page.title}}\n\n- {{page.title}}\n\n| a |\n|---|\n| {{page.title}} |\n");
        assert_eq!(document.plain_text(), "T\nT\na\nT");
        assert!(matches!(&document.blocks[1], Block::List { items, .. } if matches!(items[..], [Item { .. }])));
    }

    #[test]
    fn a_heading_s_anchor_follows_the_title_it_shows() {
        let document = post("title: My Post", "# {{page.title}}\n\n## Intro\n\n## Intro\n");
        let slugs: Vec<_> = document
            .blocks
            .iter()
            .filter_map(|block| match block {
                Block::Heading { slug, .. } => Some(slug.as_str()),
                _ => None,
            })
            .collect();
        assert_eq!(slugs, ["my-post", "intro", "intro-1"]);
    }

    #[test]
    fn placing_the_author_date_or_site_places_the_byline() {
        for body in ["By {{page.author}}", "{{page.pubDate}}", "{{page.source.title}}"] {
            let document = post("author: A\npubDate: 1 Jan 2023\nsource:\n  title: S", body);
            assert!(document.byline_placed, "{body}");
        }
        for body in [
            "{{page.title}}",
            "{{page.mood}}",
            "{{page.nothing}} {{page.source.nothing}}",
            "`{{page.author}}`",
            "no macro",
        ] {
            let document = post("author: A\ntitle: T\nmood: m", body);
            assert!(!document.byline_placed, "{body}");
        }
    }

    #[test]
    fn a_page_with_no_macros_is_unchanged() {
        let document = post("title: T", "# A\n\n# A\n\ntext {single} {{not a macro}}");
        assert_eq!(document.plain_text(), "A\nA\ntext {single} {{not a macro}}");
    }
}
