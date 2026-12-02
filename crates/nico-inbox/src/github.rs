//! GitHub: the issues of your repositories (and pull requests from others),
//! gathered in the panel, so you see in one place which project each belongs
//! to and whose turn it is to speak. Clicking one opens it on GitHub.
//!
//! Only reading: every few minutes the mailbox asks GitHub what changed since
//! last time, with a read-only token that stays in config.toml. Nothing new
//! is published: GitHub never calls in. What it learns is kept in
//! data/github.json.

use crate::config::{Github, Ntfy};
use crate::notify::Notice;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{mpsc, Arc, Mutex};
use std::time::Duration;

/// Something a person wrote: who, when, and its start.
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
pub struct Said {
    pub who: String,
    pub at: u64,
    #[serde(default)]
    pub text: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Issue {
    /// owner/name
    pub repo: String,
    pub number: u64,
    pub title: String,
    /// Its page on GitHub.
    pub url: String,
    #[serde(default)]
    pub pr: bool,
    pub open: bool,
    /// Closed: completed or not_planned; a pull request: merged or closed.
    #[serde(default)]
    pub reason: Option<String>,
    pub author: String,
    pub created: u64,
    pub updated: u64,
    #[serde(default)]
    pub comments: u64,
    /// The last comment by a person (bots do not count).
    #[serde(default)]
    pub last: Option<Said>,
    #[serde(default)]
    pub labels: Vec<String>,
    /// The start of what the issue says.
    #[serde(default)]
    pub text: String,
    /// When you last opened it from the panel.
    #[serde(default)]
    pub seen: u64,
    /// When it was closed (0 while open).
    #[serde(default)]
    pub closed: u64,
}

impl Issue {
    pub fn key(&self) -> String {
        format!("{}#{}", self.repo, self.number)
    }
    /// Who spoke last, and when: the last comment, or the issue itself.
    pub fn last_word(&self) -> (&str, u64) {
        match &self.last {
            Some(s) => (&s.who, s.at),
            None => (&self.author, self.created),
        }
    }
    pub fn last_text(&self) -> &str {
        match &self.last {
            Some(s) => &s.text,
            None => &self.text,
        }
    }
    /// Open, and the last word is someone else's.
    pub fn your_turn(&self, me: &str) -> bool {
        self.open && !self.last_word().0.eq_ignore_ascii_case(me)
    }
    /// Someone else spoke since you last opened it.
    pub fn unread(&self, me: &str) -> bool {
        let (who, at) = self.last_word();
        !who.eq_ignore_ascii_case(me) && at > self.seen
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct RepoState {
    /// The newest `updated_at` seen: the next question is "what changed since".
    #[serde(default)]
    pub since: Option<String>,
    /// The answer's ETag and the address it was for: an unchanged answer
    /// (304) costs nothing against GitHub's limit.
    #[serde(default)]
    pub etag: Option<(String, String)>,
}

/// What the repository's page says: stars, forks, watchers, the latest
/// release and how often its files were downloaded. Asked once an hour.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct RepoInfo {
    #[serde(default)]
    pub stars: u64,
    #[serde(default)]
    pub forks: u64,
    #[serde(default)]
    pub watchers: u64,
    #[serde(default)]
    pub description: String,
    /// The last push to any branch.
    #[serde(default)]
    pub pushed: u64,
    #[serde(default)]
    pub release: Option<Release>,
    /// Downloads of every file of every release.
    #[serde(default)]
    pub downloads: u64,
    #[serde(default)]
    pub checked: u64,
    /// Stars per day (day number, stars), for "+3 this week". 120 days.
    #[serde(default)]
    pub stars_log: Vec<(u64, u64)>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Release {
    pub tag: String,
    pub at: u64,
    pub url: String,
    pub downloads: u64,
}

impl RepoInfo {
    /// Stars gained in the last `days` days, once there is a count that old.
    pub fn stars_since(&self, days: u64) -> Option<i64> {
        let today = crate::now() / 86400;
        self.stars_log.iter().rev().find(|(d, _)| *d + days <= today).map(|(_, s)| self.stars as i64 - *s as i64)
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Book {
    #[serde(default)]
    pub info: BTreeMap<String, RepoInfo>,
    #[serde(default)]
    pub issues: BTreeMap<String, Issue>,
    #[serde(default)]
    pub repos: BTreeMap<String, RepoState>,
    /// The last time GitHub was asked, and what went wrong then.
    #[serde(default)]
    pub checked: u64,
    #[serde(default)]
    pub error: Option<String>,
}

/// The repositories' issues, kept up to date on a thread of their own.
pub struct Tracker {
    pub cfg: Github,
    /// Your GitHub name: what you write is never "your turn".
    pub me: String,
    pub book: Mutex<Book>,
    pub busy: AtomicBool,
    path: PathBuf,
    wake: mpsc::Sender<()>,
}

/// Colours for the repositories, in the order config.toml lists them.
const TONES: [&str; 6] = ["79,140,255", "255,184,77", "167,128,255", "61,220,151", "255,107,107", "72,207,226"];

impl Tracker {
    pub fn open(cfg: Github, data: &Path) -> (Arc<Tracker>, mpsc::Receiver<()>) {
        let path = data.join("github.json");
        let book: Book = std::fs::read(&path).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default();
        let me = cfg
            .login
            .clone()
            .filter(|l| !l.is_empty())
            .or_else(|| cfg.repos.first().and_then(|r| r.repo.split('/').next()).map(String::from))
            .unwrap_or_default();
        let (wake, rx) = mpsc::channel();
        (Arc::new(Tracker { cfg, me, book: Mutex::new(book), busy: AtomicBool::new(false), path, wake }), rx)
    }

    /// The repository's name in the panel: from config.toml, else its own.
    pub fn name(&self, repo: &str) -> String {
        self.cfg
            .repos
            .iter()
            .find(|r| r.repo.eq_ignore_ascii_case(repo))
            .and_then(|r| r.name.clone())
            .unwrap_or_else(|| repo.rsplit('/').next().unwrap_or(repo).to_string())
    }

    pub fn tone(&self, repo: &str) -> &'static str {
        let i = self.cfg.repos.iter().position(|r| r.repo.eq_ignore_ascii_case(repo)).unwrap_or(0);
        TONES[i % TONES.len()]
    }

    /// The issue's address on GitHub, marked seen. Only addresses GitHub gave.
    pub fn visit(&self, key: &str, mark: bool) -> Option<String> {
        let mut book = self.book.lock().unwrap();
        let issue = book.issues.get_mut(key)?;
        let url = issue.url.clone();
        if mark {
            issue.seen = crate::now();
            self.save(&book);
        }
        Some(url)
    }

    pub fn all_seen(&self, repo: &str) {
        let mut book = self.book.lock().unwrap();
        let t = crate::now();
        for i in book.issues.values_mut().filter(|i| repo.is_empty() || i.repo == repo) {
            i.seen = t;
        }
        self.save(&book);
    }

    /// Ask GitHub now instead of at the next turn.
    pub fn check_now(&self) {
        let _ = self.wake.send(());
    }

    fn save(&self, book: &Book) {
        let tmp = self.path.with_extension("tmp");
        if let Ok(bytes) = serde_json::to_vec_pretty(book) {
            if std::fs::write(&tmp, bytes).is_ok() {
                let _ = std::fs::rename(tmp, &self.path);
            }
        }
    }

    /// Minutes between questions: at least 2, and 10 without a token (GitHub
    /// allows 60 questions an hour without one, 5000 with one).
    fn every(&self) -> u64 {
        let least = if self.token().is_some() { 2 } else { 10 };
        self.cfg.every.max(least)
    }

    fn token(&self) -> Option<&str> {
        self.cfg.token.as_deref().filter(|t| !t.trim().is_empty())
    }
}

/// Asks GitHub every few minutes, or when the panel's Check now is pressed.
pub fn run(t: Arc<Tracker>, wake: mpsc::Receiver<()>, ntfy: Option<Ntfy>, log: impl Fn(String) + Clone + Send + 'static) {
    let client = Client { api: t.cfg.api.trim_end_matches('/').to_string(), token: t.token().map(String::from) };
    let mut forced = true;
    loop {
        t.busy.store(true, Ordering::Relaxed);
        let mut work = t.book.lock().unwrap().clone();
        let mut notices = Vec::new();
        let mut error = None;
        let mut wait = t.every() * 60;
        for r in &t.cfg.repos {
            let name = t.name(&r.repo);
            match sync_repo(&client, &mut work, &r.repo, &name, &t.me, t.cfg.pulls, &mut notices) {
                Ok(()) => {}
                Err(Fail::Limited(reset)) => {
                    let until = reset.unwrap_or(crate::now() + 900);
                    wait = until.saturating_sub(crate::now()).clamp(60, 3600);
                    error = Some(format!("GitHub's limit was reached: asking again in {} min.", wait.div_ceil(60)));
                    break;
                }
                Err(Fail::Other(e)) => {
                    log(format!("github {}: {e}", r.repo));
                    error = Some(format!("{name}: {e}"));
                }
            }
            let old = work.info.get(&r.repo).cloned().unwrap_or_default();
            if forced || crate::now() >= old.checked + 3600 {
                match repo_info(&client, &r.repo, old) {
                    Ok(info) => {
                        work.info.insert(r.repo.clone(), info);
                    }
                    Err(Fail::Other(e)) => log(format!("github {} page: {e}", r.repo)),
                    Err(Fail::Limited(_)) => break,
                }
            }
        }
        work.checked = crate::now();
        work.error = error;
        {
            // The panel may have marked some seen meanwhile
            let mut book = t.book.lock().unwrap();
            for (k, i) in work.issues.iter_mut() {
                if let Some(o) = book.issues.get(k) {
                    i.seen = i.seen.max(o.seen);
                }
            }
            *book = work;
            t.save(&book);
        }
        t.busy.store(false, Ordering::Relaxed);
        if let (Some(n), true, false) = (&ntfy, t.cfg.notify, notices.is_empty()) {
            crate::notify::github(n.clone(), notices, log.clone());
        }
        forced = wake.recv_timeout(Duration::from_secs(wait)).is_ok();
        while wake.try_recv().is_ok() {}
    }
}

#[derive(Debug)]
pub enum Fail {
    /// GitHub's limit: try again at this time (Unix seconds), if it said.
    Limited(Option<u64>),
    Other(String),
}

enum Got {
    Fresh { body: Value, etag: Option<String>, next: Option<String> },
    Same,
}

struct Client {
    api: String,
    token: Option<String>,
}

impl Client {
    fn get(&self, url: &str, etag: Option<&str>) -> Result<Got, Fail> {
        let url = if url.starts_with("http") { url.to_string() } else { format!("{}{url}", self.api) };
        let mut req = ureq::get(&url)
            .timeout(Duration::from_secs(30))
            .set("Accept", "application/vnd.github+json")
            .set("X-GitHub-Api-Version", "2022-11-28")
            .set("User-Agent", "nico-inbox");
        if let Some(t) = &self.token {
            req = req.set("Authorization", &format!("Bearer {t}"));
        }
        if let Some(e) = etag {
            req = req.set("If-None-Match", e);
        }
        match req.call() {
            Ok(r) if r.status() == 304 => Ok(Got::Same),
            Ok(r) => {
                let etag = r.header("ETag").map(String::from);
                let next = r.header("Link").and_then(next_link);
                let body = r.into_json().map_err(|e| Fail::Other(e.to_string()))?;
                Ok(Got::Fresh { body, etag, next })
            }
            Err(ureq::Error::Status(code, r)) => {
                let out = r.header("x-ratelimit-remaining") == Some("0") || r.header("retry-after").is_some();
                if (code == 403 || code == 429) && out {
                    let reset = r
                        .header("x-ratelimit-reset")
                        .and_then(|v| v.parse::<u64>().ok())
                        .or_else(|| r.header("retry-after").and_then(|v| v.parse::<u64>().ok()).map(|s| crate::now() + s));
                    return Err(Fail::Limited(reset));
                }
                let msg = r.into_json::<Value>().ok().and_then(|v| v["message"].as_str().map(String::from)).unwrap_or_default();
                Err(Fail::Other(format!("GitHub answered {code} {msg}").trim().to_string()))
            }
            Err(e) => Err(Fail::Other(e.to_string())),
        }
    }

    /// Every page of a list, up to 20 of them.
    fn all(&self, first: &str) -> Result<Vec<Value>, Fail> {
        let mut out = Vec::new();
        let mut url = Some(first.to_string());
        for _ in 0..20 {
            let Some(u) = url.take() else { break };
            if let Got::Fresh { body, next, .. } = self.get(&u, None)? {
                out.extend(list(body));
                url = next;
            }
        }
        Ok(out)
    }
}

fn list(v: Value) -> Vec<Value> {
    match v {
        Value::Array(a) => a,
        _ => Vec::new(),
    }
}

/// The rel="next" address of a Link header.
fn next_link(link: &str) -> Option<String> {
    link.split(',').find(|p| p.contains("rel=\"next\"")).and_then(|p| {
        let p = p.trim();
        Some(p.get(p.find('<')? + 1..p.find('>')?)?.to_string())
    })
}

fn bot(user: &Value) -> bool {
    user["type"].as_str() == Some("Bot") || user["login"].as_str().is_some_and(|l| l.ends_with("[bot]"))
}

/// The start of a text, on one line, for the list: without the Markdown
/// marks and HTML comments of GitHub's issue forms.
pub fn snippet(s: &str) -> String {
    let mut plain = String::new();
    let mut rest = s;
    while let Some(a) = rest.find("<!--") {
        plain.push_str(&rest[..a]);
        rest = rest[a..].find("-->").map_or("", |b| &rest[a + b + 3..]);
    }
    plain.push_str(rest);
    let lines: Vec<String> = plain
        .lines()
        .map(|l| {
            let l = l.trim_start().trim_start_matches(['#', '>']).trim_start();
            let l = l.strip_prefix("- [ ] ").or_else(|| l.strip_prefix("- [x] ")).unwrap_or(l);
            l.replace("**", "").replace("__", "").replace('`', "")
        })
        .collect();
    let text = lines.join(" ");
    let flat: Vec<&str> = text.split_whitespace().collect();
    let flat = flat.join(" ");
    let mut out: String = flat.chars().take(220).collect();
    if flat.chars().count() > 220 {
        out.push('…');
    }
    out
}

pub fn parse_issue(repo: &str, v: &Value) -> Option<Issue> {
    let number = v["number"].as_u64()?;
    if bot(&v["user"]) {
        return None;
    }
    let url = v["html_url"].as_str().filter(|u| u.starts_with("https://"))?.to_string();
    let pr = v.get("pull_request").is_some_and(|p| !p.is_null());
    let open = v["state"].as_str() == Some("open");
    let reason = if open {
        None
    } else if pr {
        Some(if v["pull_request"]["merged_at"].is_string() { "merged" } else { "closed" }.to_string())
    } else {
        Some(v["state_reason"].as_str().unwrap_or("completed").to_string())
    };
    Some(Issue {
        repo: repo.to_string(),
        number,
        title: v["title"].as_str().unwrap_or("").to_string(),
        url,
        pr,
        open,
        reason,
        author: v["user"]["login"].as_str().unwrap_or("").to_string(),
        created: parse_time(v["created_at"].as_str().unwrap_or("")),
        updated: parse_time(v["updated_at"].as_str().unwrap_or("")),
        comments: v["comments"].as_u64().unwrap_or(0),
        last: None,
        labels: v["labels"].as_array().map(|a| a.iter().filter_map(|l| l["name"].as_str().map(String::from)).collect()).unwrap_or_default(),
        text: snippet(v["body"].as_str().unwrap_or("")),
        seen: 0,
        closed: v["closed_at"].as_str().map(parse_time).unwrap_or(0),
    })
}

/// The repository's page and its releases.
fn repo_info(c: &Client, repo: &str, old: RepoInfo) -> Result<RepoInfo, Fail> {
    let Got::Fresh { body: v, .. } = c.get(&format!("/repos/{repo}"), None)? else { return Ok(old) };
    let mut info = RepoInfo {
        stars: v["stargazers_count"].as_u64().unwrap_or(0),
        forks: v["forks_count"].as_u64().unwrap_or(0),
        watchers: v["subscribers_count"].as_u64().unwrap_or(0),
        description: v["description"].as_str().unwrap_or("").to_string(),
        pushed: parse_time(v["pushed_at"].as_str().unwrap_or("")),
        checked: crate::now(),
        stars_log: old.stars_log,
        ..Default::default()
    };
    let releases = match c.get(&format!("/repos/{repo}/releases?per_page=100"), None)? {
        Got::Fresh { body, .. } => list(body),
        Got::Same => Vec::new(),
    };
    (info.release, info.downloads) = releases_sum(&releases);
    let today = crate::now() / 86400;
    info.stars_log.retain(|(d, _)| *d != today && *d + 120 > today);
    info.stars_log.push((today, info.stars));
    Ok(info)
}

/// The latest release (not a draft or a pre-release) and the downloads of all.
pub fn releases_sum(releases: &[Value]) -> (Option<Release>, u64) {
    let count = |r: &Value| r["assets"].as_array().map(|a| a.iter().filter_map(|x| x["download_count"].as_u64()).sum()).unwrap_or(0u64);
    let published: Vec<&Value> = releases.iter().filter(|r| r["draft"].as_bool() != Some(true)).collect();
    let latest = published.iter().find(|r| r["prerelease"].as_bool() != Some(true)).map(|r| Release {
        tag: r["tag_name"].as_str().unwrap_or("").to_string(),
        at: parse_time(r["published_at"].as_str().unwrap_or("")),
        url: r["html_url"].as_str().filter(|u| u.starts_with("https://")).unwrap_or("").to_string(),
        downloads: count(r),
    });
    (latest, published.iter().map(|r| count(r)).sum())
}

/// What changed in one repository since last time. The first time, its open
/// issues and those closed in the last 60 days, without notices.
fn sync_repo(c: &Client, book: &mut Book, repo: &str, name: &str, me: &str, pulls: bool, notices: &mut Vec<Notice>) -> Result<(), Fail> {
    let state = book.repos.get(repo).cloned().unwrap_or_default();
    let first = state.since.is_none();
    let (items, etag) = match &state.since {
        Some(since) => {
            let url = format!("/repos/{repo}/issues?state=all&sort=updated&direction=asc&per_page=100&since={since}");
            let tag = state.etag.as_ref().filter(|(u, _)| *u == url).map(|(_, t)| t.as_str());
            match c.get(&url, tag)? {
                Got::Same => return Ok(()),
                Got::Fresh { body, etag, next } => {
                    let mut items = list(body);
                    if let Some(n) = next {
                        items.extend(c.all(&n)?);
                    }
                    (items, etag.map(|t| (url, t)))
                }
            }
        }
        None => {
            let mut items = c.all(&format!("/repos/{repo}/issues?state=open&per_page=100"))?;
            items.extend(c.all(&format!("/repos/{repo}/issues?state=closed&per_page=100&since={}", iso(crate::now().saturating_sub(60 * 86400))))?);
            (items, None)
        }
    };
    let since_t = state.since.as_deref().map(parse_time).unwrap_or(0);
    let mut since = state.since.clone();
    let now = crate::now();
    for it in &items {
        let updated = it["updated_at"].as_str().unwrap_or("");
        if since.as_deref().is_none_or(|s| updated > s) {
            since = Some(updated.to_string());
        }
        let Some(mut issue) = parse_issue(repo, it) else { continue };
        if issue.pr && (!pulls || issue.author.eq_ignore_ascii_case(me)) {
            continue;
        }
        let key = issue.key();
        let old = book.issues.get(&key).cloned();
        if let Some(o) = &old {
            issue.seen = o.seen;
            issue.last = o.last.clone();
        }
        if old.as_ref().map_or(issue.comments > 0, |o| o.comments != issue.comments) {
            let (last, fresh) = comments(c, repo, issue.number, issue.comments, old.as_ref().map(|o| o.updated))?;
            issue.last = last;
            let theirs: Vec<&Said> = fresh.iter().filter(|s| !s.who.eq_ignore_ascii_case(me)).collect();
            if old.is_some() && !first && !theirs.is_empty() {
                let l = theirs[theirs.len() - 1];
                let body = if theirs.len() == 1 {
                    format!("{}: {}", l.who, l.text)
                } else {
                    format!("{} new comments. The last, {}: {}", theirs.len(), l.who, l.text)
                };
                notices.push(Notice {
                    title: format!("{name} #{}: {}", issue.number, issue.title),
                    body,
                    url: issue.url.clone(),
                    tags: vec!["speech_balloon"],
                });
            }
        }
        if old.is_none() {
            if first {
                // What was there before: only what waits for you shows as new
                issue.seen = if issue.your_turn(me) { 0 } else { now };
            } else if !issue.author.eq_ignore_ascii_case(me) && issue.created + 60 >= since_t {
                notices.push(Notice {
                    title: format!("{} · {name}", if issue.pr { "New pull request" } else { "New issue" }),
                    body: format!("#{} {}\n{}: {}", issue.number, issue.title, issue.author, issue.text),
                    url: issue.url.clone(),
                    tags: vec![if issue.pr { "twisted_rightwards_arrows" } else { "bug" }],
                });
            }
        }
        book.issues.insert(key, issue);
    }
    book.repos.insert(repo.to_string(), RepoState { since, etag });
    Ok(())
}

/// The last comment by a person, and the comments written after `after`.
/// Reads the last page (and the one before, if it only holds bots).
fn comments(c: &Client, repo: &str, number: u64, count: u64, after: Option<u64>) -> Result<(Option<Said>, Vec<Said>), Fail> {
    if count == 0 {
        return Ok((None, Vec::new()));
    }
    let mut page = count.div_ceil(100).max(1);
    let mut last = None;
    let mut fresh = Vec::new();
    loop {
        let body = match c.get(&format!("/repos/{repo}/issues/{number}/comments?per_page=100&page={page}"), None)? {
            Got::Fresh { body, .. } => body,
            Got::Same => Value::Null,
        };
        let page_list = list(body);
        let (l, f) = last_said(&page_list, after);
        fresh.splice(0..0, f);
        if last.is_none() {
            last = l;
        }
        if last.is_some() || page <= 1 {
            break;
        }
        page -= 1;
    }
    Ok((last, fresh))
}

/// From one page of comments, oldest first: the last one by a person, and
/// those by people written after `after`.
pub fn last_said(page: &[Value], after: Option<u64>) -> (Option<Said>, Vec<Said>) {
    let people: Vec<Said> = page
        .iter()
        .filter(|v| !bot(&v["user"]))
        .map(|v| Said {
            who: v["user"]["login"].as_str().unwrap_or("").to_string(),
            at: parse_time(v["created_at"].as_str().unwrap_or("")),
            text: snippet(v["body"].as_str().unwrap_or("")),
        })
        .collect();
    let fresh = after.map(|a| people.iter().filter(|s| s.at > a).cloned().collect()).unwrap_or_default();
    (people.last().cloned(), fresh)
}

/// 2026-11-28T14:38:32Z as Unix seconds (0 if it is not one).
pub fn parse_time(s: &str) -> u64 {
    let n = |a: usize, b: usize| s.get(a..b).and_then(|x| x.parse::<i64>().ok());
    let (Some(y), Some(m), Some(d), Some(hh), Some(mm), Some(ss)) = (n(0, 4), n(5, 7), n(8, 10), n(11, 13), n(14, 16), n(17, 19)) else {
        return 0;
    };
    let t = days_from_civil(y, m, d) * 86400 + hh * 3600 + mm * 60 + ss;
    t.max(0) as u64
}

pub fn iso(t: u64) -> String {
    let days = (t / 86400) as i64;
    let rest = t % 86400;
    let (y, m, d) = civil_from_days(days);
    format!("{y:04}-{m:02}-{d:02}T{:02}:{:02}:{:02}Z", rest / 3600, rest % 3600 / 60, rest % 60)
}

// Howard Hinnant's date algorithms
fn days_from_civil(y: i64, m: i64, d: i64) -> i64 {
    let y = if m <= 2 { y - 1 } else { y };
    let era = y.div_euclid(400);
    let yoe = y - era * 400;
    let mp = (m + 9) % 12;
    let doy = (153 * mp + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146097 + doe - 719468
}

fn civil_from_days(z: i64) -> (i64, i64, i64) {
    let z = z + 719468;
    let era = z.div_euclid(146097);
    let doe = z - era * 146097;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    (if m <= 2 { yoe + era * 400 + 1 } else { yoe + era * 400 }, m, d)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn reads_github_times() {
        assert_eq!(parse_time("1970-01-01T00:00:00Z"), 0);
        assert_eq!(parse_time("2026-11-28T14:38:32Z"), 1795876712);
        assert_eq!(iso(1795876712), "2026-11-28T14:38:32Z");
        assert_eq!(parse_time("nonsense"), 0);
    }

    #[test]
    fn counts_release_downloads() {
        let rel = vec![
            json!({"tag_name": "v0.5.0-beta", "prerelease": true, "assets": [{"download_count": 7}]}),
            json!({"tag_name": "v0.4.2", "published_at": "2026-12-01T00:00:00Z", "html_url": "https://github.com/a/b/releases/tag/v0.4.2",
                   "assets": [{"download_count": 100}, {"download_count": 20}]}),
            json!({"tag_name": "v0.4.1", "assets": [{"download_count": 300}]}),
            json!({"tag_name": "draft", "draft": true, "assets": [{"download_count": 5}]}),
        ];
        let (latest, all) = releases_sum(&rel);
        let latest = latest.unwrap();
        assert_eq!((latest.tag.as_str(), latest.downloads), ("v0.4.2", 120));
        assert_eq!(all, 427);
        let mut info = RepoInfo { stars: 50, ..Default::default() };
        let today = crate::now() / 86400;
        info.stars_log = vec![(today - 9, 40), (today - 7, 44), (today - 1, 49)];
        assert_eq!(info.stars_since(7), Some(6));
        assert_eq!(info.stars_since(30), None);
    }

    #[test]
    fn finds_the_next_page() {
        let link = r#"<https://api.github.com/repositories/1/issues?page=2>; rel="next", <https://api.github.com/repositories/1/issues?page=5>; rel="last""#;
        assert_eq!(next_link(link).as_deref(), Some("https://api.github.com/repositories/1/issues?page=2"));
        assert_eq!(next_link(r#"<https://x/?page=1>; rel="prev""#), None);
    }

    #[test]
    fn bots_never_have_the_last_word() {
        let page = vec![
            json!({"user": {"login": "Foxen842", "type": "User"}, "created_at": "2026-11-20T10:00:00Z", "body": "Still crashes"}),
            json!({"user": {"login": "snicolast", "type": "User"}, "created_at": "2026-11-21T10:00:00Z", "body": "Try   the\nnew build"}),
            json!({"user": {"login": "github-actions[bot]", "type": "Bot"}, "created_at": "2026-11-27T10:00:00Z", "body": "Closing"}),
        ];
        let (last, fresh) = last_said(&page, Some(parse_time("2026-11-20T12:00:00Z")));
        let last = last.unwrap();
        assert_eq!(last.who, "snicolast");
        assert_eq!(last.text, "Try the new build");
        assert_eq!(snippet("### What happened?\n<!-- say it -->**It** crashes at `boot`\n> quoted"), "What happened? It crashes at boot quoted");
        assert_eq!(fresh.len(), 1);
        let (none, _) = last_said(&page[2..], None);
        assert!(none.is_none());
    }

    #[test]
    fn whose_turn_it_is() {
        let v = json!({"number": 207, "html_url": "https://github.com/snicolast/SegaRally2Native/issues/207", "state": "open",
            "title": "Can't Play on Low-End PC", "user": {"login": "someone", "type": "User"}, "created_at": "2026-11-28T11:00:00Z",
            "updated_at": "2026-11-28T11:44:52Z", "comments": 0, "labels": [{"name": "bug"}], "body": "It stutters"});
        let mut i = parse_issue("snicolast/SegaRally2Native", &v).unwrap();
        assert!(!i.pr && i.open && i.your_turn("snicolast") && i.unread("snicolast"));
        assert_eq!(i.labels, vec!["bug"]);
        i.seen = crate::now();
        assert!(!i.unread("snicolast"));
        i.last = Some(Said { who: "SNicolast".into(), at: i.created + 10, text: "Which GPU?".into() });
        assert!(!i.your_turn("snicolast"));
        let bot_issue = json!({"number": 1, "html_url": "https://github.com/a/b/issues/1", "state": "open", "user": {"login": "dependabot[bot]", "type": "Bot"}});
        assert!(parse_issue("a/b", &bot_issue).is_none());
        let merged = json!({"number": 3, "html_url": "https://github.com/a/b/pull/3", "state": "closed", "user": {"login": "x"},
            "pull_request": {"merged_at": "2026-11-01T00:00:00Z"}});
        let m = parse_issue("a/b", &merged).unwrap();
        assert!(m.pr && !m.open);
        assert_eq!(m.reason.as_deref(), Some("merged"));
        let not_github = json!({"number": 4, "html_url": "javascript:alert(1)", "state": "open", "user": {"login": "x"}});
        assert!(parse_issue("a/b", &not_github).is_none());
    }
}
