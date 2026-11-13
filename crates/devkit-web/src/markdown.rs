//! WEB-010: an item's Markdown as HTML that carries none of the file's own
//! HTML or scripts, with item IDs and links to item files leading to their
//! pages (ADR 0018).

use pulldown_cmark::{
    CodeBlockKind, CowStr, Event, Options, Parser, Tag, TagEnd, TextMergeStream, html,
};

/// `text` as HTML. `id` gives the page a word that looks like an ID leads
/// to, `file` the page a relative link's path leads to; `None` leaves the
/// word as text and the link as written. HTML in the text is shown as text,
/// HTML comments are dropped, and a link or image whose scheme is not
/// `http`, `https` or `mailto` keeps only its text.
pub fn render(
    text: &str,
    id: impl Fn(&str) -> Option<String>,
    file: impl Fn(&str) -> Option<String>,
) -> String {
    let opts = Options::ENABLE_TABLES
        | Options::ENABLE_TASKLISTS
        | Options::ENABLE_STRIKETHROUGH
        | Options::ENABLE_YAML_STYLE_METADATA_BLOCKS;
    let code =
        |lang: &'static str| Event::Start(Tag::CodeBlock(CodeBlockKind::Fenced(lang.into())));
    let mut out = Vec::new();
    let mut block: Option<String> = None;
    // Inside code, IDs stay text; inside a link or image text, they cannot nest.
    let (mut in_code, mut in_link) = (false, 0usize);
    // Whether each open link or image kept its tag, to drop the matching end.
    let mut kept: Vec<bool> = Vec::new();
    for ev in TextMergeStream::new(Parser::new_ext(text, opts)) {
        match ev {
            Event::Start(Tag::HtmlBlock) => block = Some(String::new()),
            Event::Html(h) if block.is_some() => block.get_or_insert_default().push_str(&h),
            Event::End(TagEnd::HtmlBlock) => {
                let raw = block.take().unwrap_or_default();
                if !is_comment(&raw) {
                    out.extend([
                        code("html"),
                        Event::Text(raw.into()),
                        Event::End(TagEnd::CodeBlock),
                    ]);
                }
            }
            Event::Html(h) | Event::InlineHtml(h) if !is_comment(&h) => out.push(Event::Text(h)),
            Event::Html(_) | Event::InlineHtml(_) => {}
            // Frontmatter is shown as the YAML it is.
            Event::Start(Tag::MetadataBlock(_)) => {
                in_code = true;
                out.push(code("yaml"));
            }
            Event::End(TagEnd::MetadataBlock(_)) | Event::End(TagEnd::CodeBlock) => {
                in_code = false;
                out.push(Event::End(TagEnd::CodeBlock));
            }
            Event::Start(Tag::CodeBlock(_)) => {
                in_code = true;
                out.push(ev);
            }
            Event::Start(Tag::Link {
                link_type,
                dest_url,
                title,
                id: ref_id,
            }) => {
                in_link += 1;
                let dest = target(&dest_url, &file);
                kept.push(dest.is_some());
                if let Some(dest_url) = dest {
                    out.push(Event::Start(Tag::Link {
                        link_type,
                        dest_url,
                        title,
                        id: ref_id,
                    }));
                }
            }
            Event::Start(Tag::Image {
                link_type,
                dest_url,
                title,
                id: ref_id,
            }) => {
                in_link += 1;
                let dest = target(&dest_url, &file);
                kept.push(dest.is_some());
                if let Some(dest_url) = dest {
                    out.push(Event::Start(Tag::Image {
                        link_type,
                        dest_url,
                        title,
                        id: ref_id,
                    }));
                }
            }
            Event::End(TagEnd::Link | TagEnd::Image) => {
                in_link = in_link.saturating_sub(1);
                if kept.pop().unwrap_or(true) {
                    out.push(ev);
                }
            }
            Event::Text(t) if !in_code && in_link == 0 => link_ids(&t, &id, &mut out),
            ev => out.push(ev),
        }
    }
    let mut s = String::new();
    html::push_html(&mut s, out.into_iter());
    s
}

/// Whether `h` holds nothing but HTML comments.
fn is_comment(h: &str) -> bool {
    let mut rest = h.trim();
    while let Some(after) = rest.strip_prefix("<!--") {
        let Some(end) = after.find("-->") else {
            return false;
        };
        rest = after[end + 3..].trim_start();
    }
    rest.is_empty()
}

/// Where a link to `url` may lead: `http`, `https` and `mailto` as written,
/// a relative path to its item's page when `file` knows it, `None` for any
/// other scheme.
fn target<'a>(url: &CowStr<'a>, file: impl Fn(&str) -> Option<String>) -> Option<CowStr<'a>> {
    if let Some((scheme, _)) = url.split_once(':')
        && !scheme.contains(['/', '?', '#'])
    {
        let safe = ["http", "https", "mailto"]
            .iter()
            .any(|s| scheme.eq_ignore_ascii_case(s));
        return safe.then(|| url.clone());
    }
    let path = url.split('#').next().unwrap_or_default();
    Some(match file(path) {
        Some(href) if !path.is_empty() => href.into(),
        _ => url.clone(),
    })
}

/// `t` as text events, each word holding a digit that `id` resolves made a
/// link to its page.
fn link_ids(t: &str, id: impl Fn(&str) -> Option<String>, out: &mut Vec<Event<'_>>) {
    let is_word = |c: char| c.is_alphanumeric() || "-.:_".contains(c);
    let (mut done, mut at) = (0, 0);
    while let Some(off) = t[at..].find(is_word) {
        let start = at + off;
        let len = t[start..].find(|c| !is_word(c)).unwrap_or(t.len() - start);
        at = start + len;
        let raw = &t[start..at];
        let word = raw.trim_matches(['.', ':', '-', '_']);
        if !word.contains(|c: char| c.is_ascii_digit()) {
            continue;
        }
        let Some(href) = id(word) else { continue };
        let from = start + raw.find(word).unwrap_or(0);
        if from > done {
            out.push(Event::Text(t[done..from].to_string().into()));
        }
        out.extend([
            Event::Start(Tag::Link {
                link_type: pulldown_cmark::LinkType::Inline,
                dest_url: href.into(),
                title: "".into(),
                id: "".into(),
            }),
            Event::Text(word.to_string().into()),
            Event::End(TagEnd::Link),
        ]);
        done = from + word.len();
    }
    if done < t.len() {
        out.push(Event::Text(t[done..].to_string().into()));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn plain(text: &str) -> String {
        render(text, |_| None, |_| None)
    }

    // WEB-010: no HTML, script or script URL from the file reaches the page.
    #[test]
    fn html_and_scripts_are_text() {
        let h = plain(
            "<script>alert(1)</script>\n\nHi <img src=x onerror=alert(1)> there\n\n\
             [a](javascript:alert(1)) [b](JavaScript:x) [c]( data:text/html,x) ![d](vbscript:x)\n\n\
             <!-- AC:BEGIN -->\n- [x] #1 done <!-- inline -->\n<!-- AC:END -->\n",
        );
        assert!(!h.contains("<script") && h.contains("&lt;script&gt;alert(1)&lt;/script&gt;"));
        assert!(!h.contains("<img") && h.contains("&lt;img src=x onerror=alert(1)&gt;"));
        assert!(!h.to_lowercase().contains("script:") && !h.contains("data:"));
        assert!(!h.contains("</a>") && h.contains("<p>a b c d</p>"), "{h}");
        assert!(!h.contains("AC:BEGIN") && !h.contains("inline"));
        assert!(h.contains(r#"<input disabled="" type="checkbox" checked=""/>"#));
    }

    // WEB-010: headings, lists, tables, code and kept links render.
    #[test]
    fn markdown_renders() {
        let h = plain(
            "---\nid: TASK-1\n---\n# Title\n\n| a | b |\n|---|---|\n| 1 | 2 |\n\n```\n<b>x</b>\n```\n\n\
             [web](https://example.com) [mail](mailto:a@b.c) [top](#x)\n",
        );
        assert!(h.contains("<code class=\"language-yaml\">id: TASK-1\n</code>"));
        assert!(h.contains("<h1>Title</h1>") && h.contains("<td>2</td>"));
        assert!(h.contains("&lt;b&gt;x&lt;/b&gt;"));
        assert!(h.contains(r##"<a href="https://example.com">web</a>"##));
        assert!(h.contains(r##"<a href="mailto:a@b.c">mail</a>"##));
        assert!(h.contains(r##"<a href="#x">top</a>"##));
    }

    // WEB-010: IDs in text and relative links to item files lead to pages;
    // IDs in code and link text stay as written.
    #[test]
    fn ids_and_files_link() {
        let id = |w: &str| {
            ["TASK-2", "0015", "app:WEB-1"]
                .contains(&w)
                .then(|| format!("#/{w}"))
        };
        let file = |p: &str| (p == "../adr/x.md").then(|| "#/adr".to_string());
        let h = render(
            "See TASK-2, (0015) and app:WEB-1. Not TASK-3, 2015 or `TASK-2`.\n\n\
             [TASK-2 here](../adr/x.md#part) [other](other.md)\n",
            id,
            file,
        );
        assert!(h.contains(r##"See <a href="#/TASK-2">TASK-2</a>, (<a href="#/0015">0015</a>) and <a href="#/app:WEB-1">app:WEB-1</a>. Not TASK-3, 2015 or <code>TASK-2</code>."##), "{h}");
        assert!(
            h.contains(r##"<a href="#/adr">TASK-2 here</a> <a href="other.md">other</a>"##),
            "{h}"
        );
    }
}
