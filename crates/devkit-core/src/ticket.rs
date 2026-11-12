//! A Backlog.md ticket, draft or milestone file.

use crate::{Body, Frontmatter, Result};

#[derive(Debug, Clone)]
pub struct TicketDoc {
    frontmatter: Option<Frontmatter>,
    body: Body,
}

impl TicketDoc {
    /// Parses any text. Text without a closed `---` frontmatter block is all
    /// body.
    pub fn parse(src: &str) -> Self {
        let eol = if src.contains("\r\n") { "\r\n" } else { "\n" };
        let (frontmatter, rest) = Frontmatter::split(src);
        TicketDoc {
            frontmatter,
            body: Body::new(rest, eol),
        }
    }

    /// The file text: unchanged parts byte for byte, edited parts rewritten.
    pub fn render(&self) -> String {
        let mut out = String::new();
        if let Some(fm) = &self.frontmatter {
            fm.render_into(&mut out);
        }
        out.push_str(self.body.as_str());
        out
    }

    pub fn frontmatter(&self) -> Option<&Frontmatter> {
        self.frontmatter.as_ref()
    }

    pub fn frontmatter_mut(&mut self) -> Option<&mut Frontmatter> {
        self.frontmatter.as_mut()
    }

    pub fn body(&self) -> &Body {
        &self.body
    }

    pub fn body_mut(&mut self) -> &mut Body {
        &mut self.body
    }

    pub fn id(&self) -> Result<Option<String>> {
        self.str_field("id")
    }

    pub fn title(&self) -> Result<Option<String>> {
        self.str_field("title")
    }

    pub fn status(&self) -> Result<Option<String>> {
        self.str_field("status")
    }

    fn str_field(&self, key: &str) -> Result<Option<String>> {
        match &self.frontmatter {
            Some(fm) => fm.get_str(key),
            None => Ok(None),
        }
    }
}
