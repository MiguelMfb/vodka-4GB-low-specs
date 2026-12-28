//! Web pages that list mods, of any site: read by what such pages have in
//! common, not by how one of them is made.
//!
//! A list is found in what the page says of itself (Schema.org as JSON-LD), and
//! in what it shows: boxes of the same kind that each lead to a page of their
//! own. A page that only links to files is a list of those files.
//!
//! A download that needs a button, a check or an account is not worked out. It
//! is left to the player, and the file is known later by the name and the
//! SHA-256 the page tells.

use std::collections::{HashMap, HashSet};

use ego_tree::NodeId;
use reqwest::Url;
use scraper::{ElementRef, Html, Selector};
use serde_json::Value;

use super::{Listing, nothing, web_url};
use crate::marketplace::{
    fetch::{FetchError, Page},
    text::{
        describe, file_at, file_name_of, is_mod_file, parse_day, parse_size, plain, sha256_in,
        shorten, split_version, words,
    },
    types::{Delivery, ModFile, ModKey, StoredMod, short_hash},
};

const PAGE_PARTS: &[&str] = &["nav", "header", "footer", "aside", "form"];
/// How far above a link its box can be.
const LEVELS: usize = 7;
const FEWEST_BOXES: usize = 3;
const MOST_TEXT: usize = 200_000;

/// Every selector here is a constant, and the tests run each of them.
fn css(selector: &str) -> Selector {
    Selector::parse(selector).expect("a selector of this file")
}

fn text(element: ElementRef) -> String {
    let mut all = String::new();
    for part in element.text() {
        all.push_str(part);
        all.push(' ');
    }
    words(&all)
}

fn one(within: ElementRef, selector: &str) -> Option<String> {
    within
        .select(&css(selector))
        .map(text)
        .find(|text| !text.is_empty())
}

fn base_of(html: &Html, url: &Url) -> Url {
    html.select(&css("base[href]"))
        .next()
        .and_then(|base| url.join(base.attr("href")?).ok())
        .unwrap_or_else(|| url.clone())
}

fn link_of(base: &Url, element: ElementRef) -> Option<Url> {
    Url::parse(&web_url(base, element.attr("href")?)?).ok()
}

// ---------------------------------------------------- what a page points to --

#[derive(Default)]
pub struct Alternates {
    pub catalogs: Vec<String>,
    pub feeds: Vec<String>,
    /// The root of WordPress' REST interface.
    pub wordpress: Option<String>,
}

pub fn alternates(page: &Page) -> Alternates {
    let html = Html::parse_document(&page.body);
    let base = base_of(&html, &page.url);
    let mut found = Alternates::default();
    for link in html.select(&css("link[href][rel]")) {
        let Some(url) = link_of(&base, link).map(String::from) else {
            continue;
        };
        let kind = link.attr("type").unwrap_or_default().to_ascii_lowercase();
        let rel = link.attr("rel").unwrap_or_default().to_ascii_lowercase();
        // (The one word that names WordPress' interface; it is no address to ask.)
        if rel == "https://api.w.org/" {
            found.wordpress = Some(url);
        } else if !rel.split_whitespace().any(|word| word == "alternate") {
            continue;
        } else if kind == "application/json" {
            found.catalogs.push(url);
        } else if kind == "application/rss+xml" || kind == "application/atom+xml" {
            found.feeds.push(url);
        }
    }
    found
}

// -------------------------------------------------------- Schema.org (JSON) --

/// The things a page describes, with their kind.
fn described(html: &Html) -> Vec<(String, Value)> {
    fn walk(value: &Value, depth: usize, all: &mut Vec<(String, Value)>) {
        if depth == 0 {
            return;
        }
        match value {
            Value::Array(list) => list.iter().for_each(|one| walk(one, depth - 1, all)),
            Value::Object(map) => {
                let kind = match map.get("@type") {
                    Some(Value::String(kind)) => kind.clone(),
                    Some(Value::Array(kinds)) => kinds
                        .first()
                        .and_then(Value::as_str)
                        .unwrap_or_default()
                        .to_owned(),
                    _ => String::new(),
                };
                if kind == "BreadcrumbList" {
                    return;
                }
                if !kind.is_empty() {
                    all.push((kind, value.clone()));
                }
                for (name, inner) in map {
                    // (Whom and what a thing belongs to is no thing of the list.)
                    let other = ["author", "publisher", "provider", "offers", "isPartOf", "image"];
                    if !other.contains(&name.as_str()) {
                        walk(inner, depth - 1, all);
                    }
                }
            }
            _ => {}
        }
    }
    let mut all = Vec::new();
    for script in html.select(&css(r#"script[type="application/ld+json"]"#)) {
        let json: String = script.text().collect();
        if let Ok(value) = serde_json::from_str(&json) {
            walk(&value, 8, &mut all);
        }
    }
    all
}

fn is_software(kind: &str) -> bool {
    kind.ends_with("Application") || ["SoftwareSourceCode", "DataDownload"].contains(&kind)
}

/// A text, or the name or address of the thing in its place.
fn ld_text(value: &Value, names: &[&str]) -> Option<String> {
    fn of(value: &Value) -> Option<String> {
        match value {
            Value::String(text) => Some(plain(text)).filter(|text| !text.is_empty()),
            Value::Number(number) => Some(number.to_string()),
            Value::Array(all) => all.iter().find_map(of),
            Value::Object(map) => ["name", "url", "@value", "contentUrl", "@id"]
                .iter()
                .find_map(|name| of(map.get(*name)?)),
            _ => None,
        }
    }
    names.iter().find_map(|name| of(value.get(name)?))
}

/// Fills in what Schema.org says of a mod.
fn fill_from_ld(own: &mut StoredMod, base: &Url, value: &Value) {
    let item = &mut own.item;
    if let Some(author) = ld_text(value, &["author", "creator"]) {
        item.author = author;
    }
    let version = ld_text(value, &["softwareVersion", "version"]);
    item.version = version.or(item.version.take());
    let day = ld_text(value, &["dateModified", "datePublished", "uploadDate"]);
    item.updated_at = day.and_then(|t| parse_day(&t)).or(item.updated_at.take());
    let size = ld_text(value, &["fileSize", "contentSize"]);
    item.file_size_bytes = size.and_then(|t| parse_size(&t)).or(item.file_size_bytes);
    item.license = ld_text(value, &["license"]).or(item.license.take());
    if let Some(needs) = ld_text(value, &["softwareRequirements"]) {
        own.requirements = vec![shorten(&needs, 120)];
    }
    if let Some(rating) = value.get("aggregateRating") {
        let number = |name: &str| ld_text(rating, &[name]).and_then(|text| text.parse::<f32>().ok());
        let best = number("bestRating").filter(|best| *best > 0.0).unwrap_or(5.0);
        item.rating = number("ratingValue").map(|value| (value / best * 10.0).clamp(0.0, 10.0));
    }
    if let Some(text) = ld_text(value, &["description"]) {
        item.summary = shorten(&text, 240);
    }
    // ("Game / Mods / Scripts": the last says the most.)
    let category = ld_text(value, &["applicationSubCategory", "category", "genre"]);
    if let Some(category) = category
        .as_deref()
        .and_then(|text| text.rsplit(['/', '>']).next())
    {
        item.categories.push(category.trim().to_owned());
    }
    if let Some(words) = ld_text(value, &["keywords"]) {
        item.tags.extend(words.split(',').map(|word| word.trim().to_owned()));
    }
    if own.thumbnail.is_none() {
        own.thumbnail = ld_text(value, &["thumbnailUrl", "image"]).and_then(|url| web_url(base, &url));
    }
    if let Some(url) = ld_text(value, &["downloadUrl", "contentUrl"])
        .and_then(|url| Url::parse(&web_url(base, &url)?).ok())
        && let Some(name) = file_name_of(&url)
    {
        let mut file = file_at(url.as_str(), name);
        file.version = file.version.or_else(|| own.item.version.clone());
        file.sha256 = ld_text(value, &["sha256"]).and_then(|text| sha256_in(&text));
        own.files.push(file);
    }
}

/// Whether the page itself says that it lists software.
pub fn describes_mods(page: &Page) -> bool {
    let html = Html::parse_document(&page.body);
    let kinds = described(&html);
    kinds.iter().filter(|(kind, _)| is_software(kind)).count() > 1
}

// ------------------------------------------------------------------- lists --

pub fn parse_list(source: &str, page: &Page) -> Result<Listing, FetchError> {
    let html = Html::parse_document(&page.body);
    let base = base_of(&html, &page.url);
    let mut boxes = boxes(source, &html, &base);

    let mut mods = Vec::new();
    let mut described = described(&html);
    let software = described.iter().any(|(kind, _)| is_software(kind));
    described.retain(|(kind, _)| {
        if software {
            is_software(kind)
        } else {
            ["Product", "CreativeWork", "Article", "BlogPosting"].contains(&kind.as_str())
        }
    });
    if described.len() > 1 {
        for (_, value) in &described {
            let Some(title) = ld_text(value, &["name", "headline"]) else {
                continue;
            };
            let urls = ["url", "downloadUrl", "mainEntityOfPage", "@id"];
            let page_url = urls
                .iter()
                .filter_map(|name| Url::parse(&web_url(&base, &ld_text(value, &[name])?)?).ok())
                .find(|url| file_name_of(url).is_none() && *url != page.url);
            let native = page_url.as_ref().map_or(title.clone(), Url::to_string);
            // What the same mod's box shows is the ground; what the page says is exact.
            let at = boxes.iter().position(|own| {
                own.item.page_url.is_some() && own.item.page_url == page_url.as_ref().map(Url::to_string)
            });
            let mut own = match at {
                Some(at) => boxes.remove(at),
                None => StoredMod::new(ModKey::new(source, &native), title.clone()),
            };
            own.item.title = title;
            fill_from_ld(&mut own, &base, value);
            own.has_page = page_url.is_some();
            own.item.page_url = page_url.map(String::from);
            if own.has_page || !own.files.is_empty() {
                mods.push(own);
            }
        }
    }
    // (Rows that mostly lead to files are a folder of them.)
    let pages = boxes.iter().filter(|own| own.has_page).count();
    if mods.is_empty() && pages * 2 > boxes.len() {
        mods = boxes;
    }
    if mods.is_empty() {
        mods = lone_files(source, &html, &base);
    }
    if mods.is_empty() {
        return Err(if gated(&html) {
            FetchError::Challenge
        } else {
            nothing()
        });
    }
    let next = next_page(&html, &base, &page.url);
    Ok(Listing {
        mods,
        complete: next.is_none() && page.url.query().is_none() && !is_later_page(&page.url),
        next,
        name: site_name(&html),
    })
}

fn site_name(html: &Html) -> Option<String> {
    let named = html
        .select(&css(r#"meta[property="og:site_name"][content]"#))
        .next()
        .and_then(|meta| meta.attr("content"))
        .map(words);
    named
        .or_else(|| one(html.root_element(), "title"))
        .filter(|name| !name.is_empty())
        .map(|name| shorten(&name, 60))
}

/// In the page's own parts (menu, foot), not in what it is about. The header of
/// an article is about it.
fn is_page_part(element: ElementRef) -> bool {
    for above in element.ancestors().filter_map(ElementRef::wrap) {
        let name = above.value().name();
        if name == "article" || name == "main" {
            return false;
        }
        if PAGE_PARTS.contains(&name) || above.attr("role") == Some("navigation") {
            return true;
        }
    }
    false
}

/// An address that leads to one thing, not to a list, a person or the front.
fn leads_to_one(url: &Url, base: &Url) -> bool {
    let lists = [
        "tag", "tags", "category", "categories", "author", "user", "users", "login", "register",
        "page", "search", "feed", "members", "profile",
    ];
    let path = url.path().trim_matches('/');
    url.host_str() == base.host_str()
        && (!path.is_empty() || url.query().is_some())
        && url.path() != base.path()
        && !path.split('/').any(|part| lists.contains(&part))
}

/// The boxes that look alike and each lead to a page of their own.
fn boxes(source: &str, html: &Html, base: &Url) -> Vec<StoredMod> {
    // What is above each link, by how it looks: `div.card`.
    let mut alike: HashMap<String, Vec<(NodeId, usize)>> = HashMap::new();
    let mut seen = HashSet::new();
    for link in html.select(&css("a[href]")) {
        let good = link_of(base, link).is_some_and(|url| leads_to_one(&url, base));
        if !good || is_page_part(link) {
            continue;
        }
        let above = link.ancestors().filter_map(ElementRef::wrap);
        for (level, element) in std::iter::once(link).chain(above).take(LEVELS).enumerate() {
            let value = element.value();
            if matches!(value.name(), "body" | "html" | "main") {
                break;
            }
            if !seen.insert(element.id()) {
                continue;
            }
            let mut classes: Vec<&str> = value.classes().collect();
            classes.sort_unstable();
            classes.truncate(3);
            if classes.is_empty() && !matches!(value.name(), "article" | "li" | "tr") {
                continue;
            }
            let look = format!("{}.{}", value.name(), classes.join("."));
            alike.entry(look).or_default().push((element.id(), level));
        }
    }

    let mut best: (usize, usize, Vec<StoredMod>) = (0, 0, Vec::new());
    let mut looks: Vec<_> = alike.into_iter().collect();
    looks.sort_by(|a, b| a.0.cmp(&b.0));
    for (_, elements) in looks {
        if elements.len() < FEWEST_BOXES {
            continue;
        }
        let level = elements.iter().map(|(_, level)| *level).max().unwrap_or(0);
        let mut urls = HashSet::new();
        let mut worth = 0;
        let mods: Vec<StoredMod> = elements
            .iter()
            .filter_map(|(id, _)| ElementRef::wrap(html.tree.get(*id)?))
            .filter_map(|element| {
                let (own, value) = parse_box(source, element, base)?;
                urls.insert(own.item.page_url.clone()).then(|| worth += value)?;
                Some(own)
            })
            .collect();
        // (Of two that hold the same, the outer one has more in it.)
        if mods.len() >= FEWEST_BOXES && (worth, level) > (best.0, best.1) {
            best = (worth, level, mods);
        }
    }
    best.2
}

/// One box, and how much it looks like that of a mod.
fn parse_box(source: &str, element: ElementRef, base: &Url) -> Option<(StoredMod, usize)> {
    let links: Vec<(ElementRef, Url)> = std::iter::once(element)
        .filter(|own| own.value().name() == "a")
        .chain(element.select(&css("a[href]")))
        .filter_map(|link| Some((link, link_of(base, link)?)))
        .filter(|(_, url)| leads_to_one(url, base))
        .collect();
    let heading = element
        .select(&css("h1, h2, h3, h4, h5, h6, [itemprop=name]"))
        .find(|heading| !text(*heading).is_empty());
    let inside = |outer: ElementRef, inner: ElementRef| {
        outer.id() == inner.id() || inner.ancestors().any(|above| above.id() == outer.id())
    };
    let (title, url) = match heading {
        Some(heading) => {
            let own = links
                .iter()
                .find(|(link, _)| inside(heading, *link) || inside(*link, heading));
            (text(heading), &own.or(links.first())?.1)
        }
        None => {
            let (link, url) = links
                .iter()
                .max_by_key(|(link, _)| text(*link).chars().count())?;
            let title = Some(text(*link))
                .filter(|title| title.chars().count() > 2)
                .or_else(|| link.attr("title").map(words))
                .or_else(|| {
                    let picture = link.select(&css("img[alt]")).next()?;
                    picture.attr("alt").map(words)
                })?;
            (title, url)
        }
    };
    if !(2..=200).contains(&title.chars().count()) {
        return None;
    }
    let has_heading = heading.is_some();
    let mut own = StoredMod::new(ModKey::new(source, url.as_str()), title);
    own.thumbnail = pictures(element, base).into_iter().next();
    let worth = 1 + 2 * usize::from(has_heading) + 2 * usize::from(own.thumbnail.is_some());
    if let Some(name) = file_name_of(url) {
        own.files.push(file_at(url.as_str(), name));
    } else {
        own.has_page = true;
    }
    let item = &mut own.item;
    item.version = one(element, r#"[itemprop="softwareVersion"], [class*="version"]"#)
        .and_then(|text| split_version(&text).0)
        .or_else(|| split_version(&item.title).0);
    item.author = one(
        element,
        r#"[rel~="author"], [itemprop="author"], [class*="author"]"#,
    )
    .map(|name| name.trim_start_matches("by ").trim_start_matches("By ").to_owned())
    .filter(|name| name.chars().count() <= 60)
    .unwrap_or_default();
    item.updated_at = day_in(element);
    item.file_size_bytes =
        one(element, r#"[itemprop="fileSize"], [class*="size"]"#).and_then(|text| parse_size(&text));
    item.categories = element
        .select(&css(r#"[rel~="category"], [class*="categor"] a"#))
        .map(text)
        .collect();
    item.tags = element.select(&css(r#"[rel="tag"]"#)).map(text).collect();
    item.summary = one(
        element,
        r#"[itemprop="description"], [class*="desc"], [class*="excerpt"], [class*="summary"], p"#,
    )
    .filter(|summary| *summary != item.title)
    .map(|summary| shorten(&summary, 240))
    .unwrap_or_default();
    item.page_url = Some(url.to_string());
    Some((own, worth))
}

fn day_in(element: ElementRef) -> Option<String> {
    element
        .select(&css("time"))
        .find_map(|time| parse_day(time.attr("datetime").unwrap_or(&text(time))))
}

/// A page that is only links to files, such as the index of a folder.
fn lone_files(source: &str, html: &Html, base: &Url) -> Vec<StoredMod> {
    files_in(html.root_element(), base)
        .into_iter()
        .map(|file| {
            let title = Some(file.variant.replace(['-', '_'], " "))
                .filter(|title| !title.is_empty())
                .unwrap_or_else(|| file.name.clone());
            // (All versions of a file are one mod.)
            let mut own = StoredMod::new(ModKey::new(source, &title), title);
            own.item.page_url = Some(base.to_string());
            own.files.push(file);
            own
        })
        .fold(Vec::<StoredMod>::new(), |mut mods, own| {
            match mods.iter_mut().find(|other| other.item.key == own.item.key) {
                Some(other) => other.files.extend(own.files),
                None => mods.push(own),
            }
            mods
        })
}

fn is_later_page(url: &Url) -> bool {
    url.path().contains("page")
}

fn next_page(html: &Html, base: &Url, here: &Url) -> Option<String> {
    let good = |url: &Url| url.host_str() == here.host_str() && url != here;
    let marked = html
        .select(&css(r#"link[rel="next"][href], a[rel~="next"][href], a.next[href], .next a[href]"#))
        .filter_map(|link| link_of(base, link))
        .find(good);
    if let Some(url) = marked {
        return Some(url.into());
    }
    let links: Vec<(String, Url)> = html
        .select(&css("a[href]"))
        .filter_map(|link| {
            let label = Some(text(link))
                .filter(|label| !label.is_empty())
                .or_else(|| link.attr("aria-label").map(words))?;
            Some((label.to_lowercase(), link_of(base, link)?))
        })
        .filter(|(_, url)| good(url))
        .collect();
    let arrows = ["next", "next page", "next →", "next »", "next ›", "›", "»", "→", ">"];
    if let Some((_, url)) = links.iter().find(|(label, _)| arrows.contains(&label.as_str())) {
        return Some(url.to_string());
    }
    // "1 2 3": the number after the one that is no link.
    let numbers: Vec<(u32, &Url)> = links
        .iter()
        .filter_map(|(label, url)| Some((label.parse().ok()?, url)))
        .filter(|(number, _)| (1..10_000).contains(number))
        .collect();
    let has = |number: u32| numbers.iter().find(|(own, _)| *own == number);
    let current = (1..10_000).find(|number| has(*number).is_none())?;
    has(current + 1).map(|(_, url)| url.to_string())
}

// ------------------------------------------------------------- one mod's page --

/// Files and pictures in a part of a page.
pub struct Part {
    pub files: Vec<ModFile>,
    pub pictures: Vec<String>,
}

pub fn parse_part(base: &Url, html: &str) -> Part {
    let html = Html::parse_fragment(html);
    Part {
        files: files_in(html.root_element(), base),
        pictures: pictures(html.root_element(), base),
    }
}

/// Adds what a mod's own page tells to what the list told.
pub fn read_detail(own: &mut StoredMod, page: &Page) -> Result<(), FetchError> {
    let html = Html::parse_document(&page.body);
    let base = base_of(&html, &page.url);
    let root = html.root_element();
    let meta = |name: &str| {
        let selector = format!(r#"meta[property="{name}"][content], meta[name="{name}"][content]"#);
        let meta = html.select(&css(&selector)).next()?;
        Some(words(meta.attr("content")?)).filter(|text| !text.is_empty())
    };

    let described = described(&html);
    let node = described
        .iter()
        .find(|(kind, _)| is_software(kind))
        .or_else(|| {
            let kinds = ["Product", "CreativeWork", "Article", "BlogPosting", "NewsArticle"];
            described.iter().find(|(kind, _)| kinds.contains(&kind.as_str()))
        });
    let (categories, tags) = (own.item.categories.clone(), own.item.tags.clone());
    own.files.clear();
    if let Some((_, value)) = node {
        fill_from_ld(own, &base, value);
    }
    if !categories.is_empty() {
        own.item.categories = categories;
    }
    own.item.tags.extend(tags);

    // What the page is about: its text, its pictures and its files.
    let about = [
        r#"[itemprop="description"]"#,
        "article",
        "main",
        r#"[class*="content"]"#,
        "body",
    ]
    .iter()
    .find_map(|selector| {
        html.select(&css(selector))
            .filter(|part| !is_page_part(*part))
            .max_by_key(|part| text(*part).len())
            .filter(|part| text(*part).len() > 40)
    });
    if let Some(about) = about {
        let inner = about.inner_html();
        let short = inner.get(..MOST_TEXT).unwrap_or(&inner);
        own.description_html = describe(&format!("<div>{short}</div>"));
    } else if let Some(text) = meta("og:description").or_else(|| meta("description")) {
        own.description_html = describe(&text);
    }
    let main = html
        .select(&css("main, article"))
        .max_by_key(|part| text(*part).len())
        .unwrap_or(root);
    let found = pictures(main, &base);
    if !found.is_empty() {
        own.screenshots = found;
    }
    if let Some(url) = meta("og:image").and_then(|url| web_url(&base, &url)) {
        if own.thumbnail.is_none() {
            own.thumbnail = Some(url.clone());
        }
        if own.screenshots.is_empty() {
            own.screenshots.push(url);
        }
    }

    let item = &mut own.item;
    if item.author.is_empty() {
        item.author = meta("author")
            .or_else(|| one(main, r#"[rel~="author"], [itemprop="author"]"#))
            .filter(|name| name.chars().count() <= 60)
            .unwrap_or_default();
    }
    if item.summary.is_empty() {
        let text = meta("og:description").or_else(|| meta("description"));
        item.summary = shorten(&text.unwrap_or_else(|| plain(&own.description_html)), 240);
    }
    if item.license.is_none() {
        item.license = one(root, r#"[rel~="license"]"#);
    }
    let day = meta("article:modified_time").and_then(|text| parse_day(&text));
    item.updated_at = day.or_else(|| day_in(main)).or(item.updated_at.take());
    let version = one(main, r#"[itemprop="softwareVersion"]"#)
        .or_else(|| one(root, "h1"))
        .and_then(|text| split_version(&text).0);

    for file in files_in(root, &base) {
        if !own.files.iter().any(|other| other.id == file.id) {
            own.files.push(file);
        }
    }
    if own.files.is_empty() {
        own.files = files_behind(&html, page.url.as_str());
    }
    for file in &mut own.files {
        file.version = file.version.take().or_else(|| version.clone());
        // Of one file, the page's hash can only be its own.
        if file.sha256.is_none() && file.name.is_empty() {
            file.sha256 = sha256_in(&page.body);
        }
    }
    own.item.version = version.or(own.item.version.take());
    Ok(())
}

/// The links to files in a part of a page, with the size and the SHA-256 that
/// stand beside them.
fn files_in(part: ElementRef, base: &Url) -> Vec<ModFile> {
    let mut files: Vec<ModFile> = Vec::new();
    for link in part.select(&css("a[href]")) {
        let Some(url) = link_of(base, link) else {
            continue;
        };
        let named = link
            .attr("download")
            .map(str::trim)
            .filter(|name| is_mod_file(name))
            .map(str::to_owned);
        let Some(name) = file_name_of(&url).or(named) else {
            continue;
        };
        if files.iter().any(|file| file.id == short_hash(url.as_str())) {
            continue;
        }
        let mut file = file_at(url.as_str(), name);
        let row = row_of(link, &|row| {
            row.select(&css("a[href]"))
                .filter_map(|other| file_name_of(&link_of(base, other)?).map(|_| other.attr("href")))
                .collect::<HashSet<_>>()
                .len()
                <= 1
        });
        fill_from_row(&mut file, row);
        files.push(file);
    }
    files
}

/// The largest box around `element` that is still about it alone.
fn row_of<'a>(element: ElementRef<'a>, alone: &dyn Fn(ElementRef<'a>) -> bool) -> ElementRef<'a> {
    element
        .ancestors()
        .filter_map(ElementRef::wrap)
        .take(6)
        .take_while(|above| !matches!(above.value().name(), "body" | "main" | "article"))
        .take_while(|above| alone(*above))
        .last()
        .unwrap_or(element)
}

fn fill_from_row(file: &mut ModFile, row: ElementRef) {
    file.sha256 = sha256_in(&row.html());
    let shown = text(row);
    if file.version.is_none() {
        let rest = shown.replace(&file.name, " ");
        file.version = split_version(&rest).0;
    }
    let words: Vec<&str> = shown.split(' ').collect();
    file.size_bytes = words.windows(2).find_map(|pair| parse_size(&pair.join(" ")));
    file.date = day_in(row);
}

/// The files of a page that gives them only through a button, a check or an
/// account: known by the names it shows, or one without a name.
fn files_behind(html: &Html, page: &str) -> Vec<ModFile> {
    let behind = |name: String, native: &str| ModFile {
        id: short_hash(native),
        delivery: Delivery::Page {
            url: page.to_owned(),
        },
        ..file_at("", name)
    };
    let mut files: Vec<ModFile> = Vec::new();
    let names = |element: ElementRef| -> Vec<String> {
        element
            .text()
            .map(words)
            .filter(|text| text.len() < 160 && is_mod_file(text))
            .collect()
    };
    for node in html.root_element().descendants() {
        let Some(own) = node.value().as_text().map(|text| words(text)) else {
            continue;
        };
        if own.len() >= 160 || !is_mod_file(&own) || files.iter().any(|file| file.name == own) {
            continue;
        }
        let Some(around) = node.parent().and_then(ElementRef::wrap) else {
            continue;
        };
        let mut file = behind(own.clone(), &own);
        let row = row_of(around, &|row| names(row).iter().all(|name| *name == own));
        fill_from_row(&mut file, row);
        files.push(file);
    }
    if files.is_empty() && (gated(html) || offers_download(html)) {
        files.push(behind(String::new(), page));
    }
    files
}

/// The page has a check for people on it.
fn gated(html: &Html) -> bool {
    let signs = concat!(
        ".cf-turnstile, .g-recaptcha, .h-captcha, [data-sitekey], ",
        r#"iframe[src*="captcha"], iframe[src*="challenges."]"#
    );
    html.select(&css(signs)).next().is_some()
}

fn offers_download(html: &Html) -> bool {
    let words = [
        "download", "télécharger", "descargar", "herunterladen", "scarica", "baixar", "pobierz",
        "скачать", "indir", "下载", "下載", "ダウンロード", "다운로드", "تحميل", "تنزيل",
    ];
    html.select(&css("a, button, input[type=submit]")).any(|button| {
        let label = format!("{} {}", text(button), button.attr("value").unwrap_or_default());
        let label = label.to_lowercase();
        label.chars().count() < 80 && words.iter().any(|word| label.contains(word))
    })
}

/// The pictures of a part of a page, without its icons.
fn pictures(part: ElementRef, base: &Url) -> Vec<String> {
    let mut found: Vec<String> = Vec::new();
    for image in part.select(&css("img")) {
        let small = ["width", "height"].iter().any(|side| {
            let size: Option<f32> = image.attr(side).and_then(|size| size.parse().ok());
            size.is_some_and(|size| size < 90.0)
        });
        let about = format!(
            "{} {}",
            image.attr("class").unwrap_or_default(),
            image.attr("src").unwrap_or_default()
        )
        .to_lowercase();
        let no_picture = ["avatar", "logo", "icon", "emoji", "gravatar", "pixel", "spinner"];
        if small || no_picture.iter().any(|word| about.contains(word)) {
            continue;
        }
        // (Pictures that come late have their address elsewhere at first.)
        let set = image.attr("srcset").or(image.attr("data-srcset"));
        let from_set = set.and_then(|set| set.split(',').next_back()?.split_whitespace().next());
        let url = ["data-src", "data-lazy-src", "data-original", "src"]
            .iter()
            .filter_map(|name| image.attr(name))
            .chain(from_set)
            .find_map(|url| web_url(base, url));
        if let Some(url) = url
            && !found.contains(&url)
        {
            found.push(url);
        }
    }
    // A link around a small picture leads to the large one.
    for link in part.select(&css("a[href]")) {
        let Some(url) = link_of(base, link) else {
            continue;
        };
        let path = url.path().to_ascii_lowercase();
        let ends = [".png", ".jpg", ".jpeg", ".webp", ".avif", ".gif"];
        if !ends.iter().any(|end| path.ends_with(end)) {
            continue;
        }
        let small = link
            .select(&css("img[src]"))
            .find_map(|image| web_url(base, image.attr("src")?));
        let large = url.to_string();
        if let Some(at) = small.and_then(|small| found.iter().position(|own| *own == small)) {
            found[at] = large;
        }
    }
    let mut seen = HashSet::new();
    found.retain(|url| seen.insert(url.clone()));
    found
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::marketplace::adapters::finish;

    const SOURCE: &str = "0123456789abcdef";

    fn page(url: &str, body: &str) -> Page {
        Page {
            url: Url::parse(url).unwrap(),
            body: body.into(),
            total_pages: None,
        }
    }

    fn list(body: &str) -> Result<Listing, FetchError> {
        parse_list(SOURCE, &page("https://example.com/mods/", body))
    }

    fn cards(count: usize) -> String {
        (1..=count)
            .map(|n| {
                format!(
                    r#"<div class="cell"><article class="card new"><a href="/mods/{n}-camp"><img data-src="/img/{n}.webp" src="data:x"></a>
                    <header><h3><a href="/mods/{n}-camp">Camp {n} v1.{n}</a></h3></header><span class="card-author">By Someone {n}</span>
                    <time datetime="2026-12-0{n}T10:00:00Z">x</time><p>Tent number {n}.</p>
                    <a href="/category/scripts" rel="category tag">Scripts</a><span class="file-size">1{n} KB</span></article></div>"#
                )
            })
            .collect()
    }

    #[test]
    fn boxes_that_look_alike_are_mods() {
        let html = format!(
            r#"<title>Mods of Example</title><header><a href="/a" class="m">A</a><a href="/b" class="m">B</a><a href="/c" class="m">C</a><a href="/d" class="m">D</a></header>
            <main>{}<nav><span>1</span><a href="/mods/page/2/">2</a><a href="/mods/page/3/">3</a></nav></main>
            <footer><li><a href="/x">X</a></li><li><a href="/y">Y</a></li><li><a href="/z">Z</a></li><li><a href="/w">W</a></li></footer>"#,
            cards(3)
        );
        let list = list(&html).unwrap();
        assert_eq!(list.name.as_deref(), Some("Mods of Example"));
        assert_eq!(list.mods.len(), 3);
        let own = &list.mods[1];
        assert_eq!(own.item.title, "Camp 2 v1.2");
        assert_eq!(own.item.version.as_deref(), Some("1.2"));
        assert_eq!(own.item.author, "Someone 2");
        assert_eq!(own.item.updated_at.as_deref(), Some("2026-12-02"));
        assert_eq!(own.item.summary, "Tent number 2.");
        assert_eq!(own.item.categories, ["Scripts"]);
        assert_eq!(own.item.file_size_bytes, Some(12 * 1024));
        assert_eq!(
            own.item.page_url.as_deref(),
            Some("https://example.com/mods/2-camp")
        );
        assert_eq!(own.thumbnail.as_deref(), Some("https://example.com/img/2.webp"));
        assert!(own.has_page);
        assert_eq!(list.next.as_deref(), Some("https://example.com/mods/page/2/"));
        assert!(!list.complete);
    }

    #[test]
    fn what_a_page_says_of_itself_is_exact() {
        let html = format!(
            r#"<script type="application/ld+json">{{"@type":"CollectionPage","hasPart":[
            {{"@type":"SoftwareApplication","name":"Camp 1","url":"/mods/1-camp","softwareVersion":"3.0","softwareRequirements":"A script loader","fileSize":"2048 Bytes",
              "author":{{"@type":"Person","name":"Exact"}},"applicationSubCategory":"Mods / Weapons","aggregateRating":{{"ratingValue":"4","bestRating":"5"}}}},
            {{"@type":"SoftwareApplication","name":"Hidden","downloadUrl":"/files/hidden-2.0.zip"}}]}}</script>
            <main>{}</main><link rel="next" href="?page=2">"#,
            cards(4)
        );
        let list = list(&html).unwrap();
        assert_eq!(list.mods.len(), 2);
        let own = &list.mods[0];
        assert_eq!(own.item.title, "Camp 1");
        assert_eq!(own.item.version.as_deref(), Some("3.0"));
        assert_eq!(own.item.author, "Exact");
        assert_eq!(own.requirements, ["A script loader"]);
        assert_eq!(own.item.rating, Some(8.0));
        assert_eq!(own.item.file_size_bytes, Some(2048));
        assert!(own.item.categories.contains(&"Weapons".to_owned()));
        // The picture is from its box.
        assert!(own.thumbnail.is_some());
        assert_eq!(list.mods[1].files[0].version.as_deref(), Some("2.0"));
        assert_eq!(list.next.as_deref(), Some("https://example.com/mods/?page=2"));
    }

    #[test]
    fn a_folder_of_files_is_a_list() {
        let hash = "ab".repeat(32);
        let html = format!(
            r#"<h1>Index of /mods</h1><pre><a href="../">..</a></pre><table>
            <tr><td><a href="camp-1.0.zip">camp-1.0.zip</a></td><td>12 KB</td></tr>
            <tr><td><a href="camp-1.1.zip">camp-1.1.zip</a></td><td>13 KB</td><td>{hash}</td></tr>
            <tr><td><a href="drive.asi">drive.asi</a></td></tr><tr><td><a href="notes.txt">notes</a></td></tr></table>"#
        );
        let mut list = list(&html).unwrap();
        list.mods.iter_mut().for_each(finish);
        let camp = list.mods.iter().find(|own| own.item.title == "camp").unwrap();
        assert_eq!(camp.item.version.as_deref(), Some("1.1"));
        assert_eq!(camp.files.len(), 2);
        assert_eq!(camp.files[0].sha256, Some(hash));
        assert_eq!(camp.files[0].size_bytes, Some(13 * 1024));
        assert_eq!(camp.files[1].sha256, None);
        assert!(list.mods.iter().any(|own| own.files[0].name == "drive.asi"));
    }

    #[test]
    fn a_page_without_mods_says_so() {
        assert!(matches!(list("<p>Hello</p>"), Err(FetchError::Format(_))));
        assert!(matches!(list(""), Err(FetchError::Format(_))));
        let check = r#"<p>Are you human?</p><div class="cf-turnstile" data-sitekey="x"></div>"#;
        assert!(matches!(list(check), Err(FetchError::Challenge)));
        // Cut anywhere, a page gives less and never fails otherwise.
        let whole = cards(4);
        for cut in (0..whole.len()).step_by(37) {
            let _ = list(&whole[..cut]);
        }
    }

    fn detail(body: &str) -> StoredMod {
        let mut own = StoredMod::new(ModKey::new(SOURCE, "x"), "Camp".into());
        own.item.categories = vec!["Scripts".into()];
        read_detail(&mut own, &page("https://example.com/mods/1-camp", body)).unwrap();
        finish(&mut own);
        own
    }

    #[test]
    fn a_mods_page_has_its_files_and_text() {
        let hash = "cd".repeat(32);
        let own = detail(&format!(
            r#"<meta property="og:image" content="/og.png"><meta property="article:modified_time" content="2026-12-20T00:00:00Z">
            <nav><p>Menu that is long enough to be taken for a text of the page by mistake</p></nav>
            <main><h1>Camp v2.1</h1><p>Put up a tent anywhere on the coast, and sleep.</p><script>bad()</script>
            <a href="/img/big.png"><img src="/img/small.png"></a><img src="/avatar/1.png"><img src="/i.png" width="16">
            <ul class="files"><li>Full, 2 MB <a href="/get/camp-2.1-full.zip">Get</a> <a href="https://check.example/file/{hash}">report</a></li>
            <li>Lite <a href="/get/camp-2.1-lite.7z">Get</a></li></ul></main>"#
        ));
        assert_eq!(own.item.version.as_deref(), Some("2.1"));
        assert_eq!(own.item.updated_at.as_deref(), Some("2026-12-20"));
        assert_eq!(own.item.categories, ["Scripts"]);
        assert!(own.description_html.contains("Put up a tent"));
        assert!(!own.description_html.contains("bad()") && !own.description_html.contains("Menu"));
        assert_eq!(own.screenshots, ["https://example.com/img/big.png"]);
        assert_eq!(own.files.len(), 2);
        let full = own.files.iter().find(|file| file.name.contains("full")).unwrap();
        assert_eq!(full.sha256, Some(hash));
        assert_eq!(full.size_bytes, Some(2 * 1024 * 1024));
        assert_eq!(full.variant, "camp full");
        let lite = own.files.iter().find(|file| file.name.contains("lite")).unwrap();
        assert_eq!(lite.sha256, None);
        assert!(own.files.iter().all(|file| file.latest));
    }

    #[test]
    fn a_download_behind_a_button_is_left_to_the_player() {
        let (one, two) = ("ab".repeat(32), "cd".repeat(32));
        let own = detail(&format!(
            r##"<main><h1>Camp</h1><ul><li><div><b>1.1 Full</b></div><span>camp_full.zip</span><i data-x="{one}"></i><a href="#">Download</a></li>
            <li><span>camp_lite.zip</span><i data-x="{two}"></i><a href="#">Download</a></li></ul><div class="g-recaptcha"></div></main>"##
        ));
        assert_eq!(own.files.len(), 2);
        let full = own.files.iter().find(|file| file.name == "camp_full.zip").unwrap();
        assert_eq!(full.sha256, Some(one));
        assert_eq!(full.version.as_deref(), Some("1.1"));
        let page = "https://example.com/mods/1-camp";
        assert_eq!(full.delivery, Delivery::Page { url: page.into() });

        // One without a name, but the page tells its hash.
        let own = detail(&format!("<main>SHA-256 {two} <button>Télécharger</button></main>"));
        assert_eq!(own.files.len(), 1);
        assert_eq!(own.files[0].name, "");
        assert_eq!(own.files[0].sha256, Some(two));
        // And a page that offers nothing.
        assert!(detail("<main>Only words about a tent</main>").files.is_empty());
    }

    #[test]
    fn a_page_tells_where_else_to_look() {
        let found = alternates(&page(
            "https://example.com/",
            r#"<link rel="alternate" type="application/json" href="/mods.json"><link rel="alternate" type="application/rss+xml" href="/feed">
            <link rel="https://api.w.org/" href="/wp-json/"><link rel="stylesheet" href="/a.css">"#,
        ));
        assert_eq!(found.catalogs, ["https://example.com/mods.json"]);
        assert_eq!(found.feeds, ["https://example.com/feed"]);
        assert_eq!(found.wordpress.as_deref(), Some("https://example.com/wp-json/"));
    }
}
