//! Announcements from the author: help wanted, a call for testers, something
//! every user must know. They are not news of a game. Read from
//! `announcements.json` in the launcher's public repository; the format is in
//! `docs/announcements.md`.

use crate::{err, http_get, Result};
use serde::{Deserialize, Serialize};

pub const URL: &str = "https://raw.githubusercontent.com/snicolast/NicoLauncher-Hub/main/announcements.json";

/// At most this many link buttons; "Close" is always added by the launcher.
const MAX_BUTTONS: usize = 2;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Announcement {
    /// Never reused: the launcher remembers which ids the user closed.
    pub id: String,
    /// YYYY-MM-DD, shown in the window.
    #[serde(default)]
    pub date: String,
    /// YYYY-MM-DD: from that day on it is not shown.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub expires: Option<String>,
    /// `info`, or `important` (opens by itself at start).
    #[serde(default = "info")]
    pub level: String,
    /// A project id: shown only to users who have that game installed.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub game: Option<String>,
    /// The short tag on the megaphone ("Help wanted").
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub label: Option<String>,
    pub title: String,
    /// A picture at the top of the window: a path in this repository
    /// (`art/announcements/...`) or a raw.githubusercontent.com URL. Read as
    /// a URL; anything else is dropped.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub image: Option<String>,
    /// Plain text: a line is a paragraph, "- " starts an item of a list.
    #[serde(default)]
    pub body: Vec<String>,
    #[serde(default)]
    pub buttons: Vec<Button>,
    /// A launcher version: only launchers older than it show the
    /// announcement ("update the launcher to use..."). Launchers older than
    /// this key ignore it and show the announcement, which is the point.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub before_launcher: Option<String>,
    /// A launcher version: only that one and newer show the announcement
    /// ("what the new look brings"), and only to users who started with an
    /// older one (`news_to`). Only read in the `newer_launchers` list, which
    /// older launchers never read; see `parse`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub from_launcher: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Button {
    pub label: String,
    pub url: String,
}

fn info() -> String {
    "info".into()
}

#[derive(Deserialize)]
struct File {
    #[serde(default)]
    announcements: Vec<serde_json::Value>,
    /// Announcements for a launcher version and newer, each with its
    /// `from_launcher`. They are in a list of their own because launchers
    /// that do not know `from_launcher` would show them (and an important
    /// one would open, and be closed for good, before the update); those
    /// launchers do not know this list either, so they never see them.
    #[serde(default)]
    newer_launchers: Vec<serde_json::Value>,
}

/// The announcements in the file, newest first. One that cannot be read (a
/// missing key, a typo) is left out without hiding the others; unknown keys
/// are ignored, so later versions can add some.
pub fn parse(text: &str) -> Result<Vec<Announcement>> {
    let file: File = serde_json::from_str(text).map_err(err("Bad announcements file"))?;
    let current = env!("CARGO_PKG_VERSION");
    let read = |v: serde_json::Value| serde_json::from_value::<Announcement>(v).ok();
    let newer = file.newer_launchers.into_iter().filter_map(read).filter(|a| {
        // Without a version it cannot say which launchers it is for
        a.from_launcher.as_deref().is_some_and(|v| version(v).is_some() && !older(current, v))
    });
    let mut list: Vec<Announcement> = file
        .announcements
        .into_iter()
        .filter_map(read)
        .map(|mut a| {
            // Launchers older than 0.4.0 do not read it here, so neither do these
            a.from_launcher = None;
            a
        })
        .chain(newer)
        .filter(|a| !a.id.trim().is_empty() && !a.title.trim().is_empty())
        .filter(|a| a.before_launcher.as_deref().is_none_or(|v| older(current, v)))
        .map(|mut a| {
            if a.level != "important" {
                a.level = info();
            }
            // Only web pages, opened in the browser: nothing else is a link
            a.buttons.retain(|b| b.url.starts_with("https://") && !b.label.trim().is_empty());
            a.buttons.truncate(MAX_BUTTONS);
            a.image = a.image.as_deref().and_then(image_url);
            a
        })
        .collect();
    let mut seen = std::collections::HashSet::new();
    list.retain(|a| seen.insert(a.id.clone()));
    list.sort_by(|a, b| b.date.cmp(&a.date));
    Ok(list)
}

/// Whether version `a` comes before `b` ("0.3.9" before "0.3.21"). A version
/// that cannot be read is not older: the announcement is not shown.
fn older(a: &str, b: &str) -> bool {
    matches!((version(a), version(b)), (Some(a), Some(b)) if a < b)
}

/// "0.3.21" as [0, 3, 21]; `None` when it is not a version.
fn version(v: &str) -> Option<Vec<u32>> {
    v.trim().trim_start_matches('v').split('.').map(|n| n.parse::<u32>().ok()).collect()
}

/// Where the window loads a picture from. Only GitHub's raw files: the
/// launcher's page refuses pictures from anywhere else, and a picture in this
/// repository is reviewed like the rest of the announcement.
fn image_url(image: &str) -> Option<String> {
    let image = image.trim();
    if let Some(rest) = image.strip_prefix(IMAGE_HOST) {
        return crate::registry::is_plain_relative(rest).then(|| image.to_string());
    }
    crate::registry::is_plain_relative(image).then(|| crate::registry::hub_raw_url(&image.replace('\\', "/")))
}

const IMAGE_HOST: &str = "https://raw.githubusercontent.com/";

pub fn fetch() -> Result<Vec<Announcement>> {
    parse(&http_get(URL)?.into_string().map_err(err("Bad announcements file"))?)
}

/// Whether it is news to a user who started with launcher `started_with`
/// (`None`: before 0.4.0, which did not record it). One with `from_launcher`
/// tells what that version changed, so it is only for users who started with
/// an older one: someone new to the launcher has nothing to compare it with.
pub fn news_to(a: &Announcement, started_with: Option<&str>) -> bool {
    a.from_launcher.as_deref().is_none_or(|v| started_with.is_none_or(|s| older(s, v)))
}

/// Whether it is from before the user started, on `first_day` (`None`: before
/// the launcher recorded it). Someone new has not missed anything: it counts
/// as seen, and is still in the window for who opens it. One without a date
/// cannot say, so it is not.
pub fn from_before(a: &Announcement, first_day: Option<&str>) -> bool {
    !a.date.is_empty() && first_day.is_some_and(|d| a.date.as_str() < d)
}

/// Today as YYYY-MM-DD (UTC).
pub fn today() -> String {
    crate::update::timestamp()[..10].to_string()
}

/// Whether the user should see it: not expired on `today`, and, when it is
/// about one game, that game is installed.
pub fn shown(a: &Announcement, today: &str, installed: impl Fn(&str) -> bool) -> bool {
    a.expires.as_deref().is_none_or(|e| today < e) && a.game.as_deref().is_none_or(installed)
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE: &str = r#"{
      "schema": 1,
      "announcements": [
        { "id": "old", "date": "2026-10-01", "title": "Old one", "body": ["Hello"] },
        { "id": "help", "date": "2026-11-14", "expires": "2027-03-01", "level": "info", "label": "Help wanted",
          "title": "Help wanted", "body": ["Text", "- item"], "something_new": true,
          "buttons": [ { "label": "I can help", "url": "https://github.com/x" },
                       { "label": "Bad", "url": "file:///C:/Windows" },
                       { "label": "Two", "url": "https://a" }, { "label": "Three", "url": "https://b" } ] },
        { "id": "sr2", "date": "2026-11-13", "level": "urgent!!", "game": "segarally2", "title": "Testers",
          "image": "art/announcements/sr2-deck.jpg" },
        { "id": "", "title": "No id" },
        { "id": "broken", "title": 5 },
        { "id": "help", "date": "2026-11-15", "title": "Same id again" }
      ]
    }"#;

    #[test]
    fn parses_newest_first_and_skips_bad_entries() {
        let list = parse(SAMPLE).unwrap();
        let ids: Vec<&str> = list.iter().map(|a| a.id.as_str()).collect();
        assert_eq!(ids, ["help", "sr2", "old"]);
        assert_eq!(list[0].title, "Help wanted");
        assert_eq!(list[0].body, ["Text", "- item"]);
    }

    #[test]
    fn keeps_two_https_buttons_and_known_levels() {
        let list = parse(SAMPLE).unwrap();
        let labels: Vec<&str> = list[0].buttons.iter().map(|b| b.label.as_str()).collect();
        assert_eq!(labels, ["I can help", "Two"]);
        assert_eq!(list[1].level, "info");
        assert_eq!(list[2].level, "info");
    }

    #[test]
    fn images_come_from_github_only() {
        let list = parse(SAMPLE).unwrap();
        assert_eq!(list[0].image, None);
        assert_eq!(
            list[1].image.as_deref(),
            Some("https://raw.githubusercontent.com/snicolast/NicoLauncher-Hub/main/art/announcements/sr2-deck.jpg")
        );
        let one = |image: &str| {
            let text = format!(r#"{{"announcements":[{{"id":"a","title":"A","image":{image:?}}}]}}"#);
            parse(&text).unwrap().remove(0).image
        };
        let raw = "https://raw.githubusercontent.com/snicolast/SegaRally2Native/main/docs/img/hero.jpg";
        assert_eq!(one(raw).as_deref(), Some(raw));
        assert_eq!(one("http://raw.githubusercontent.com/a/b/main/x.png"), None);
        assert_eq!(one("https://example.com/x.png"), None);
        assert_eq!(one("https://raw.githubusercontent.com/../x.png"), None);
        assert_eq!(one("../x.png"), None);
        assert_eq!(one("/x.png"), None);
        assert_eq!(one("C:\\x.png"), None);
        assert_eq!(one("file:///C:/x.png"), None);
        assert_eq!(one(""), None);
    }

    #[test]
    fn hides_expired_and_games_not_installed() {
        let list = parse(SAMPLE).unwrap();
        let none = |_: &str| false;
        assert!(shown(&list[0], "2026-11-14", none));
        assert!(shown(&list[0], "2027-02-28", none));
        assert!(!shown(&list[0], "2027-03-01", none));
        assert!(!shown(&list[1], "2026-11-14", none));
        assert!(shown(&list[1], "2026-11-14", |id| id == "segarally2"));
    }

    #[test]
    fn a_broken_file_is_an_error() {
        assert!(parse("not json").is_err());
        assert!(parse("{}").unwrap().is_empty());
    }

    #[test]
    fn the_files_in_the_repository_parse() {
        parse(include_str!("../../../announcements.json")).unwrap();
        assert_eq!(parse(include_str!("../../../examples/announcements.json")).unwrap().len(), 2);
    }

    #[test]
    fn today_is_a_date() {
        let t = today();
        assert_eq!(t.len(), 10);
        assert_eq!(&t[4..5], "-");
    }

    #[test]
    fn before_launcher_is_for_older_launchers_only() {
        assert!(older("0.3.9", "0.3.21"));
        assert!(older("0.3.20", "0.3.21"));
        assert!(!older("0.3.21", "0.3.21"));
        assert!(!older("1.0.0", "0.3.21"));
        assert!(!older("0.3.20", "soon"));
        let json = |v: &str| format!(r#"{{"announcements":[{{"id":"a","date":"2026-11-24","title":"Update","before_launcher":"{v}"}}]}}"#);
        assert!(parse(&json("999.0.0")).unwrap().len() == 1);
        assert!(parse(&json(env!("CARGO_PKG_VERSION"))).unwrap().is_empty());
    }

    #[test]
    fn newer_launchers_are_for_users_who_came_from_older_ones() {
        let text = r#"{"announcements":[{"id":"all","date":"2026-11-01","title":"For all"}],
          "newer_launchers":[{"id":"look","date":"2026-12-02","title":"New look","from_launcher":"0.1.0"}]}"#;
        let list = parse(text).unwrap();
        let (look, all) = (&list[0], &list[1]);
        assert!(news_to(look, None));
        assert!(news_to(look, Some("0.0.9")));
        assert!(!news_to(look, Some("0.1.0")));
        assert!(!news_to(look, Some("0.2.0")));
        assert!(news_to(all, Some("0.2.0")));
    }

    #[test]
    fn those_from_before_the_user_started_are_not_new() {
        let text = r#"{"announcements":[{"id":"a","date":"2026-12-18","title":"A"},{"id":"b","title":"No date"}]}"#;
        let list = parse(text).unwrap();
        assert!(from_before(&list[0], Some("2026-12-26")));
        assert!(from_before(&list[0], Some("2026-12-19")));
        assert!(!from_before(&list[0], Some("2026-12-18")));
        assert!(!from_before(&list[0], Some("2026-12-01")));
        assert!(!from_before(&list[0], None));
        assert!(!from_before(&list[1], Some("2026-12-26")));
    }

    #[test]
    fn newer_launchers_need_that_version() {
        let json = |list: &str, v: &str| {
            format!(r#"{{"{list}":[{{"id":"a","date":"2026-12-02","title":"New look","from_launcher":"{v}"}}]}}"#)
        };
        let now = env!("CARGO_PKG_VERSION");
        assert_eq!(parse(&json("newer_launchers", now)).unwrap().len(), 1);
        assert_eq!(parse(&json("newer_launchers", "0.1.0")).unwrap().len(), 1);
        assert!(parse(&json("newer_launchers", "999.0.0")).unwrap().is_empty());
        assert!(parse(&json("newer_launchers", "soon")).unwrap().is_empty());
        let none = r#"{"newer_launchers":[{"id":"a","date":"2026-12-02","title":"New look"}]}"#;
        assert!(parse(none).unwrap().is_empty());
        // In the usual list every launcher shows it, as the older ones do
        assert_eq!(parse(&json("announcements", "999.0.0")).unwrap().len(), 1);
        // Both lists come out together, newest first
        let both = r#"{"announcements":[{"id":"old","date":"2026-11-01","title":"Old"}],
          "newer_launchers":[{"id":"new","date":"2026-12-02","title":"New","from_launcher":"0.1.0"}]}"#;
        let ids: Vec<String> = parse(both).unwrap().into_iter().map(|a| a.id).collect();
        assert_eq!(ids, ["new", "old"]);
    }
}
