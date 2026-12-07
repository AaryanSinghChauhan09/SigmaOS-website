// SPDX-License-Identifier: GPL-3.0-or-later
//! SigmaOS-website — static site/page builder for SigmaOS docs.
#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::fmt;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SiteError {
    EmptyRoute,
    EmptyTitle,
    Duplicate(String),
    NotFound(String),
}

impl fmt::Display for SiteError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::EmptyRoute => write!(f, "route must not be empty"),
            Self::EmptyTitle => write!(f, "title must not be empty"),
            Self::Duplicate(r) => write!(f, "duplicate route: {r}"),
            Self::NotFound(r) => write!(f, "route not found: {r}"),
        }
    }
}

impl std::error::Error for SiteError {}

/// A single page: route -> title + markdown-ish body.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Page {
    pub route: String,
    pub title: String,
    /// Body content; `{{title}}` expands to the page title at render time.
    pub body: String,
}

impl Page {
    pub fn new(
        route: impl Into<String>,
        title: impl Into<String>,
        body: impl Into<String>,
    ) -> Result<Self, SiteError> {
        let route = route.into();
        let title = title.into();
        if route.trim().is_empty() {
            return Err(SiteError::EmptyRoute);
        }
        if !route.starts_with('/') {
            return Err(SiteError::EmptyRoute);
        }
        if title.trim().is_empty() {
            return Err(SiteError::EmptyTitle);
        }
        Ok(Self {
            route,
            title,
            body: body.into(),
        })
    }
}

/// Site: ordered page registry + render to HTML.
#[derive(Debug, Default, Clone, Serialize, Deserialize)]
pub struct Site {
    name: String,
    pages: BTreeMap<String, Page>,
}

impl Site {
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            pages: BTreeMap::new(),
        }
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn add(&mut self, page: Page) -> Result<(), SiteError> {
        if self.pages.contains_key(&page.route) {
            return Err(SiteError::Duplicate(page.route));
        }
        self.pages.insert(page.route.clone(), page);
        Ok(())
    }

    pub fn get(&self, route: &str) -> Result<&Page, SiteError> {
        self.pages
            .get(route)
            .ok_or_else(|| SiteError::NotFound(route.to_string()))
    }

    pub fn remove(&mut self, route: &str) -> Result<Page, SiteError> {
        self.pages
            .remove(route)
            .ok_or_else(|| SiteError::NotFound(route.to_string()))
    }

    pub fn routes(&self) -> Vec<&str> {
        self.pages.keys().map(String::as_str).collect()
    }

    /// Render one page to a full HTML document.
    pub fn render_page(&self, route: &str) -> Result<String, SiteError> {
        let p = self.get(route)?;
        Ok(render_html(&self.name, &p.title, &p.body))
    }

    /// Render the whole site as an index page linking all routes.
    pub fn render_index(&self) -> String {
        let mut links = String::new();
        for r in self.routes() {
            let p = &self.pages[r];
            links.push_str(&format!("<li><a href=\"{r}\">{}</a></li>\n", p.title));
        }
        let body = format!("<h1>{}</h1>\n<ul>\n{links}</ul>", self.name);
        render_html(&self.name, &self.name, &body)
    }

    pub fn to_json(&self) -> Result<String, serde_json::Error> {
        serde_json::to_string_pretty(self)
    }

    pub fn from_json(text: &str) -> Result<Self, serde_json::Error> {
        serde_json::from_str(text)
    }
}

fn render_html(site: &str, title: &str, body: &str) -> String {
    format!(
        "<!DOCTYPE html>\n<html>\n<head>\n<meta charset=\"utf-8\">\n<title>{site} — {title}</title>\n</head>\n<body>\n<article>\n{body}\n</article>\n</body>\n</html>\n"
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_add_and_get_page_aaa() {
        let mut s = Site::new("docs");
        s.add(Page::new("/", "Home", "welcome").unwrap()).unwrap();
        assert_eq!(s.get("/").unwrap().title, "Home");
    }

    #[test]
    fn test_route_must_start_with_slash_aaa() {
        assert!(Page::new("home", "t", "b").is_err());
        assert!(Page::new("/ok", "t", "b").is_ok());
    }

    #[test]
    fn test_duplicate_route_rejected_aaa() {
        let mut s = Site::new("d");
        let p = Page::new("/a", "A", "x").unwrap();
        s.add(p.clone()).unwrap();
        assert_eq!(s.add(p).unwrap_err(), SiteError::Duplicate("/a".into()));
    }

    #[test]
    fn test_render_page_contains_title_aaa() {
        let mut s = Site::new("mysite");
        s.add(Page::new("/about", "About Us", "<p>hi</p>").unwrap())
            .unwrap();
        let html = s.render_page("/about").unwrap();
        assert!(html.contains("<title>mysite — About Us</title>"));
        assert!(html.contains("<p>hi</p>"));
    }

    #[test]
    fn test_index_lists_routes_aaa() {
        let mut s = Site::new("docs");
        s.add(Page::new("/", "Home", "").unwrap()).unwrap();
        s.add(Page::new("/guide", "Guide", "").unwrap()).unwrap();
        let idx = s.render_index();
        assert!(idx.contains("href=\"/guide\""));
        assert!(idx.contains("href=\"/\""));
    }

    #[test]
    fn test_json_roundtrip_aaa() {
        let mut s = Site::new("site");
        s.add(Page::new("/x", "X", "body").unwrap()).unwrap();
        let back = Site::from_json(&s.to_json().unwrap()).unwrap();
        assert_eq!(back.routes(), vec!["/x"]);
    }
}
