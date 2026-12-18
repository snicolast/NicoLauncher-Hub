//! The panel: the mailbox as a mail client. Folders on the left, the list in
//! the middle, the open message on the right (one column on a phone). From
//! there the author answers, marks important, archives, blocks and deletes.
//! Served only on the panel's port, which only your own machines reach
//! (Tailscale serve, not funnel). Every change needs the token the page was
//! made with, so another website cannot press its buttons for you.

use crate::github::{Book, Issue, Tracker};
use crate::notify::{about_name, kind_name};
use crate::store::{Blocked, Stored};

pub fn esc(s: &str) -> String {
    s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;").replace('\'', "&#39;")
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum View {
    Inbox,
    Unread,
    Important,
    ToAnswer,
    Replied,
    Flagged,
    Archived,
    Blocked,
}

const VIEWS: [View; 8] = [View::Inbox, View::Unread, View::Important, View::ToAnswer, View::Replied, View::Flagged, View::Archived, View::Blocked];

impl View {
    pub fn parse(q: &str) -> View {
        VIEWS.into_iter().find(|v| v.key() == q).unwrap_or(View::Inbox)
    }
    fn key(self) -> &'static str {
        match self {
            View::Inbox => "inbox",
            View::Unread => "unread",
            View::Important => "important",
            View::ToAnswer => "toanswer",
            View::Replied => "replied",
            View::Flagged => "flagged",
            View::Archived => "archived",
            View::Blocked => "blocked",
        }
    }
    fn label(self) -> &'static str {
        match self {
            View::Inbox => "Inbox",
            View::Unread => "Unread",
            View::Important => "Important",
            View::ToAnswer => "To answer",
            View::Replied => "Answered",
            View::Flagged => "Flagged",
            View::Archived => "Archived",
            View::Blocked => "Blocked",
        }
    }
    fn icon(self) -> &'static str {
        match self {
            View::Inbox => ICON_INBOX,
            View::Unread => ICON_DOT,
            View::Important => ICON_STAR,
            View::ToAnswer => ICON_REPLY,
            View::Replied => ICON_CHECK,
            View::Flagged => ICON_FLAG,
            View::Archived => ICON_ARCHIVE,
            View::Blocked => ICON_BAN,
        }
    }
    pub fn shows(self, m: &Stored) -> bool {
        match self {
            View::Inbox => !m.archived,
            View::Unread => !m.read && !m.archived,
            View::Important => m.important,
            View::ToAnswer => m.reply.is_none() && !m.archived,
            View::Replied => m.reply.is_some(),
            View::Flagged => !m.flags.is_empty() && !m.archived,
            View::Archived => m.archived,
            View::Blocked => false,
        }
    }
}

/// What the page shows: a folder, maybe narrowed by kind, game and words,
/// and maybe one message open.
#[derive(Clone, Debug, Default)]
pub struct Query {
    pub view: String,
    pub id: String,
    pub q: String,
    pub kind: String,
    pub about: String,
    /// GitHub views: only this repository (owner/name).
    pub repo: String,
}

impl Query {
    pub fn parse(pairs: &[(String, String)]) -> Query {
        let get = |k: &str| pairs.iter().find(|(n, _)| n == k).map(|(_, v)| v.trim().to_string()).unwrap_or_default();
        Query { view: get("view"), id: get("id"), q: get("q"), kind: get("kind"), about: get("about"), repo: get("repo") }
    }
    fn view(&self) -> View {
        View::parse(&self.view)
    }
    /// This query with some parts changed, as a link.
    fn link(&self, change: &[(&str, &str)]) -> String {
        let mut parts = [
            ("view", self.view.as_str()),
            ("q", self.q.as_str()),
            ("kind", self.kind.as_str()),
            ("about", self.about.as_str()),
            ("repo", self.repo.as_str()),
            ("id", self.id.as_str()),
        ];
        for (k, v) in change {
            if let Some(p) = parts.iter_mut().find(|(n, _)| n == k) {
                p.1 = v;
            }
        }
        let qs: Vec<String> = parts.iter().filter(|(_, v)| !v.is_empty()).map(|(k, v)| format!("{k}={}", enc(v))).collect();
        format!("/?{}", qs.join("&"))
    }
    fn matches(&self, m: &Stored) -> bool {
        if !self.kind.is_empty() && m.message.kind != self.kind {
            return false;
        }
        if !self.about.is_empty() && about_key(m) != self.about {
            return false;
        }
        if self.q.is_empty() {
            return true;
        }
        let hay = format!(
            "{} {} {} {} {}",
            m.message.title,
            m.message.text,
            m.message.system.as_deref().unwrap_or(""),
            m.message.contact.as_deref().unwrap_or(""),
            m.reply.as_ref().map(|r| r.text.as_str()).unwrap_or("")
        )
        .to_lowercase();
        self.q.to_lowercase().split_whitespace().all(|w| hay.contains(w))
    }
}

fn enc(s: &str) -> String {
    s.bytes()
        .map(|b| if b.is_ascii_alphanumeric() || b"-_.~".contains(&b) { (b as char).to_string() } else { format!("%{b:02X}") })
        .collect()
}

/// The game (or "launcher", or "recomp") a message is about, for the filter.
fn about_key(m: &Stored) -> String {
    match m.message.about.as_deref() {
        Some(a) if !a.is_empty() => a.to_string(),
        _ => m.message.kind.clone(),
    }
}

fn about_label(m: &Stored) -> String {
    about_name(m).unwrap_or_else(|| if m.message.kind == "recomp" { "New recomp".into() } else { "General".into() })
}

fn hidden(token: &str, back: &str, id: &str) -> String {
    format!(
        "<input type=hidden name=token value={token}><input type=hidden name=back value=\"{back}\"><input type=hidden name=id value=\"{id}\">",
        back = esc(back),
        id = esc(id)
    )
}

fn button(token: &str, back: &str, id: &str, act: &str, label: &str, icon: &str, class: &str) -> String {
    let confirm = match act {
        "delete" => " onsubmit=\"return confirm('Delete this message for good?')\"",
        "block" => " onsubmit=\"return confirm('Block this sender? Their messages will be dropped.')\"",
        _ => "",
    };
    format!(
        "<form method=post action=/act{confirm}>{h}<button name=do value={act} class=\"tool {class}\" title=\"{label}\">{icon}<span>{label}</span></button></form>",
        h = hidden(token, back, id)
    )
}

fn kind_short(kind: &str) -> &'static str {
    match kind {
        "idea" => "Idea",
        "recomp" => "Recomp",
        _ => "Contact",
    }
}

/// One line of the list.
fn row(m: &Stored, query: &Query, open: bool) -> String {
    let msg = &m.message;
    let mut marks = String::new();
    if m.important {
        marks += &format!("<span class=\"mark star\" title=Important>{ICON_STAR}</span>");
    }
    if !m.flags.is_empty() {
        marks += &format!("<span class=\"mark warn\" title=\"{}\">{ICON_FLAG}</span>", esc(&m.flags.join(", ")));
    }
    let state = match &m.reply {
        Some(r) if r.read.is_some() => format!(
            "<span class=\"state read\" title=\"Answered, read\">{ICON_CHECK}{}</span>",
            r.reaction.as_deref().map(|e| format!("<b>{}</b>", esc(e))).unwrap_or_default()
        ),
        Some(_) => format!("<span class=\"state answered\" title=\"Answered, not read yet\">{ICON_REPLY}</span>"),
        None => String::new(),
    };
    let snippet: String = msg.text.chars().take(140).collect();
    format!(
        "<a href=\"{href}\" class=\"row {kind}{unread}{open}\" id=\"r-{id}\">\
           <span class=dot></span>\
           <span class=rmain><span class=rtop><span class=rtitle>{title}</span>{marks}<time data-t={t} data-short></time></span>\
           <span class=rsub><span class=\"pill {kind}\">{kname}</span><span class=rabout>{about}</span>{state}</span>\
           <span class=rsnip>{snip}</span></span>\
         </a>",
        href = esc(&query.link(&[("id", &m.id)])),
        kind = esc(&msg.kind),
        unread = if m.read { "" } else { " unread" },
        open = if open { " on" } else { "" },
        id = esc(&m.id),
        title = esc(&msg.title),
        t = m.received,
        kname = kind_short(&msg.kind),
        about = esc(&about_label(m)),
        snip = esc(&snippet),
    )
}

/// The answer under the open message: a box to write it, or the answer
/// sent, with whether the user has collected it, read it, and their emoji.
fn answer(m: &Stored, token: &str, back: &str) -> String {
    let form = |text: &str, label: &str| {
        format!(
            "<form method=post action=/act class=compose>{h}\
             <textarea name=text maxlength={max} placeholder=\"Write an answer. Only the launcher that sent this sees it, the next time it starts or refreshes.\">{text}</textarea>\
             <div class=crow><span class=dim>Plain text · they can write back from the launcher: it comes as a new message</span><button name=do value=reply class=\"btn primary\">{ICON_SEND}{label}</button></div></form>",
            h = hidden(token, back, &m.id),
            max = crate::store::REPLY_MAX,
            text = esc(text)
        )
    };
    match &m.reply {
        None => format!("<section class=answer><h3>Answer</h3>{}</section>", form("", "Send answer")),
        Some(r) => {
            let steps = [
                ("Sent", Some(r.at)),
                ("Collected", r.delivered),
                ("Read", r.read),
            ];
            let track: String = steps
                .iter()
                .map(|(label, t)| match t {
                    Some(t) => format!("<li class=done>{ICON_CHECK}<span>{label}</span><time data-t={t}></time></li>"),
                    None => format!("<li><span class=ring></span><span>{label}</span><time></time></li>"),
                })
                .collect();
            let reaction = r.reaction.as_deref().map(|e| format!("<div class=reaction title=\"Their reaction\">{}</div>", esc(e))).unwrap_or_default();
            let safe = if r.read.is_some() { "<p class=\"hint ok\">Read: you can archive or delete this message, their launcher keeps its copy.</p>" } else { "" };
            let remove = format!(
                "<form method=post action=/act onsubmit=\"return confirm('Remove this answer? If it was not collected yet, it never arrives.')\">{h}<button name=do value=unreply class=\"btn ghost bad\">Remove answer</button></form>",
                h = hidden(token, back, &m.id)
            );
            format!(
                "<section class=answer><h3>Your answer</h3>\
                 <div class=sent><div class=bubble><p>{text}</p></div>{reaction}</div>\
                 <ol class=track>{track}</ol>{safe}\
                 <details><summary>Change the answer</summary>{change}</details>\
                 <div class=aend>{remove}</div></section>",
                text = esc(&r.text).replace('\n', "</p><p>"),
                change = form(&r.text, "Save answer"),
            )
        }
    }
}

/// The open message.
fn detail(m: &Stored, all: &[Stored], token: &str, query: &Query, blocked: &Blocked) -> String {
    let msg = &m.message;
    // A reply to one of your answers: what it answers, with a link to it
    let replying = msg.reply_to.as_deref().filter(|r| !r.is_empty()).map(|r| match all.iter().find(|o| o.id == r) {
        Some(o) => format!(
            "<a class=inreply href=\"{href}\">{ICON_REPLY}<span><span class=dim>Reply to your answer on</span> <b>{title}</b></span></a>",
            href = esc(&query.link(&[("id", &o.id), ("view", "replied"), ("q", ""), ("kind", ""), ("about", "")])),
            title = esc(&o.message.title)
        ),
        None => format!("<div class=inreply>{ICON_REPLY}<span class=dim>Reply to your answer on a deleted message</span></div>"),
    }).unwrap_or_default();
    let back = query.link(&[]);
    let is_blocked = blocked.keys.iter().any(|k| *k == msg.sender || *k == m.address);
    let mut tools = String::new();
    tools += &if m.important {
        button(token, &back, &m.id, "unimportant", "Important", ICON_STAR, "starred")
    } else {
        button(token, &back, &m.id, "important", "Mark important", ICON_STAR, "")
    };
    tools += &button(token, &back, &m.id, "unread", "Mark unread", ICON_DOT, "");
    tools += &if m.archived {
        button(token, &back, &m.id, "unarchive", "Back to inbox", ICON_INBOX, "")
    } else {
        button(token, &back, &m.id, "archive", "Archive", ICON_ARCHIVE, "")
    };
    if !is_blocked {
        tools += &button(token, &back, &m.id, "block", "Block sender", ICON_BAN, "warn");
    }
    tools += &button(token, &back, &m.id, "delete", "Delete", ICON_TRASH, "bad");
    let flags: String = m.flags.iter().map(|f| format!("<span class=flag>{ICON_FLAG}{}</span>", esc(f))).collect();
    let title = match msg.system.as_deref().filter(|s| !s.is_empty()) {
        Some(s) => format!("{} <span class=dim>· {}</span>", esc(&msg.title), esc(s)),
        None => esc(&msg.title),
    };
    let contact = msg.contact.as_deref().filter(|c| !c.is_empty())
        .map(|c| format!("<div class=contact><span class=dim>Contact</span> <b>{}</b></div>", esc(c))).unwrap_or_default();
    let details: String = msg.details.iter().map(|(k, v)| format!("<dt>{}</dt><dd>{}</dd>", esc(k), esc(v))).collect();
    let late = msg.written.filter(|w| m.received.saturating_sub(*w) > 600)
        .map(|w| format!(" · written <time data-t={w}></time>")).unwrap_or_default();
    let text = if msg.text.trim().is_empty() { "<p class=dim>(no text)</p>".to_string() } else { format!("<p>{}</p>", esc(&msg.text).replace('\n', "</p><p>")) };
    format!(
        "<article class=\"detail {kind}\">\
           <a class=back href=\"{list}\">{ICON_BACK}Back</a>\
           <div class=toolbar>{tools}</div>\
           <header><div class=dtags><span class=\"pill {kind}\">{kname}</span><span class=rabout>{about}</span>{flags}{blocked_note}</div>\
           <h1>{title}</h1>\
           <div class=meta><time data-t={received}></time>{late}</div></header>\
           {replying}<div class=body>{text}</div>{contact}\
           <dl class=specs>{details}</dl>\
           <div class=sender>Sender <code>{sender}</code> · {address}{lang}</div>\
           {answer}\
         </article>",
        kind = esc(&msg.kind),
        list = esc(&query.link(&[("id", "")])),
        kname = kind_name(&msg.kind),
        about = esc(&about_label(m)),
        blocked_note = if is_blocked { "<span class=flag>blocked</span>" } else { "" },
        received = m.received,
        sender = esc(&msg.sender.chars().take(8).collect::<String>()),
        address = esc(&m.address),
        lang = msg.lang.as_deref().map(|l| format!(" · {}", esc(l))).unwrap_or_default(),
        answer = if is_blocked { String::new() } else { answer(m, token, &back) },
    )
}

/// The GitHub folders: whose turn it is, everything open, and closed.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum GhView {
    Turn,
    Open,
    Theirs,
    Closed,
}

const GH_VIEWS: [GhView; 4] = [GhView::Turn, GhView::Open, GhView::Theirs, GhView::Closed];

impl GhView {
    pub fn parse(q: &str) -> Option<GhView> {
        GH_VIEWS.into_iter().find(|v| v.key() == q)
    }
    fn key(self) -> &'static str {
        match self {
            GhView::Turn => "gh-turn",
            GhView::Open => "gh-open",
            GhView::Theirs => "gh-theirs",
            GhView::Closed => "gh-closed",
        }
    }
    fn label(self) -> &'static str {
        match self {
            GhView::Turn => "Your turn",
            GhView::Open => "All open",
            GhView::Theirs => "Their turn",
            GhView::Closed => "Closed",
        }
    }
    fn icon(self) -> &'static str {
        match self {
            GhView::Turn => ICON_REPLY,
            GhView::Open => ICON_ISSUE,
            GhView::Theirs => ICON_CLOCK,
            GhView::Closed => ICON_DONE,
        }
    }
    pub fn shows(self, i: &Issue, me: &str) -> bool {
        match self {
            GhView::Turn => i.your_turn(me),
            GhView::Open => i.open,
            GhView::Theirs => i.open && !i.your_turn(me),
            GhView::Closed => !i.open,
        }
    }
}

impl Query {
    fn matches_issue(&self, i: &Issue, name: &str) -> bool {
        if !self.repo.is_empty() && i.repo != self.repo {
            return false;
        }
        if self.q.is_empty() {
            return true;
        }
        let hay = format!("{name} #{} {} {} {} {} {}", i.number, i.title, i.author, i.last_word().0, i.last_text(), i.labels.join(" ")).to_lowercase();
        self.q.to_lowercase().split_whitespace().all(|w| hay.contains(w))
    }
}

/// The issue's state as an icon, a colour and words.
fn issue_state(i: &Issue) -> (&'static str, &'static str, &'static str) {
    match (i.pr, i.open, i.reason.as_deref()) {
        (false, true, _) => (ICON_ISSUE, "open", "Open issue"),
        (true, true, _) => (ICON_PR, "open", "Open pull request"),
        (false, false, Some("not_planned")) => (ICON_SKIP, "skip", "Closed as not planned"),
        (false, false, _) => (ICON_DONE, "done", "Closed as completed"),
        (true, false, Some("merged")) => (ICON_MERGED, "done", "Merged"),
        (true, false, _) => (ICON_PR, "bad", "Closed pull request"),
    }
}

fn gh_link(i: &Issue, token: &str) -> String {
    format!("/gh?id={}&t={token}", enc(&i.key()))
}

/// Big numbers short: 950, 1.2k, 59k, 1.3M.
fn short(n: u64) -> String {
    match n {
        0..=999 => n.to_string(),
        1000..=9_999 => format!("{:.1}k", n as f64 / 1000.0).replace(".0k", "k"),
        10_000..=999_999 => format!("{}k", (n + 500) / 1000),
        _ => format!("{:.1}M", n as f64 / 1_000_000.0).replace(".0M", "M"),
    }
}

/// A round badge with someone's initials, in a colour of their own.
fn avatar(name: &str, me: &str) -> String {
    let parts: Vec<&str> = name.split(|c: char| !c.is_ascii_alphanumeric()).filter(|p| !p.is_empty()).collect();
    let ini: String = match parts.as_slice() {
        [a, b, ..] => a.chars().take(1).chain(b.chars().take(1)).collect(),
        [a] => a.chars().filter(|c| c.is_ascii_alphabetic()).take(2).collect(),
        [] => "?".into(),
    };
    let hue = name.to_lowercase().bytes().fold(7u32, |h, b| h.wrapping_mul(31).wrapping_add(b as u32)) % 360;
    let mine = if name.eq_ignore_ascii_case(me) { " me" } else { "" };
    format!("<span class=\"av{mine}\" style=\"--h:{hue}\" title=\"{n}\">{i}</span>", n = esc(name), i = esc(&ini.to_uppercase()))
}

/// One issue in the list. Clicking it opens it on GitHub.
fn gh_row(i: &Issue, t: &Tracker, token: &str) -> String {
    let (who_raw, at) = i.last_word();
    let mine = who_raw.eq_ignore_ascii_case(&t.me);
    let who = if mine { "You".to_string() } else { who_raw.to_string() };
    let (icon, class, words) = issue_state(i);
    let days = crate::now().saturating_sub(at) / 86400;
    let turn = if i.your_turn(&t.me) {
        let wait = if days >= 1 { format!(" · {days}d") } else { String::new() };
        format!("<span class=\"turn{}\" title=\"Waiting for you\">Your turn{wait}</span>", if days >= 3 { " late" } else { "" })
    } else if i.open {
        "<span class=\"turn theirs\">Their turn</span>".to_string()
    } else {
        String::new()
    };
    let labels: String = i.labels.iter().take(3).map(|l| format!("<span class=label>{}</span>", esc(l))).collect();
    let comments = if i.comments > 0 { format!("<span class=cc title=Comments>{ICON_COMMENT}{}</span>", i.comments) } else { String::new() };
    format!(
        "<a href=\"{href}\" target=_blank rel=noopener class=\"row gh{unread}\" style=\"--tone:{tone}\">\
           <span class=dot></span>{av}\
           <span class=rmain>\
             <span class=rtop><span class=\"pill repo\">{name}</span><span class=\"st {class}\" title=\"{words}\">{icon}</span><span class=num>#{n}</span>{turn}<time data-t={at} data-short></time></span>\
             <span class=gtitle>{title}</span>\
             <span class=rlast><b>{who}</b><span>{text}</span></span>\
             <span class=rfoot>{labels}{comments}</span>\
           </span>\
           <span class=ext title=\"Open on GitHub\">{ICON_EXT}</span>\
         </a>",
        href = esc(&gh_link(i, token)),
        unread = if i.unread(&t.me) { " unread" } else { "" },
        av = avatar(who_raw, &t.me),
        tone = t.tone(&i.repo),
        name = esc(&t.name(&i.repo)),
        n = i.number,
        title = esc(&i.title),
        who = esc(&who),
        text = esc(i.last_text()),
    )
}

/// The right side in the GitHub folders: totals, each repository with its
/// stars, releases and issues, and what happened lately.
fn gh_overview(t: &Tracker, book: &Book, query: &Query, token: &str) -> String {
    let back = query.link(&[]);
    let now = crate::now();
    let week = now.saturating_sub(7 * 86400);
    let status = if t.busy.load(std::sync::atomic::Ordering::Relaxed) {
        "<span class=spin></span>Checking GitHub…".to_string()
    } else if book.checked == 0 {
        "Not checked yet".to_string()
    } else {
        format!("<span>Checked <time data-t={} data-ago></time> · every {} min</span>", book.checked, t.cfg.every.max(2))
    };
    let check = button(token, &back, "", "ghcheck", "Check now", ICON_REFRESH, "");
    let error = book.error.as_deref().map(|e| format!("<p class=gherr>{ICON_FLAG}<span>{}</span></p>", esc(e))).unwrap_or_default();
    let issues: Vec<&Issue> = book.issues.values().collect();
    let link = |view: GhView, repo: &str| esc(&Query { view: view.key().into(), repo: repo.into(), ..Default::default() }.link(&[]));

    // Totals
    let turn = issues.iter().filter(|i| i.your_turn(&t.me)).count();
    let open_issues = issues.iter().filter(|i| i.open && !i.pr).count();
    let open_prs = issues.iter().filter(|i| i.open && i.pr).count();
    let new_week = issues.iter().filter(|i| i.created >= week).count();
    let closed_week = issues.iter().filter(|i| !i.open && i.closed >= week).count();
    let infos: Vec<&crate::github::RepoInfo> = t.cfg.repos.iter().filter_map(|r| book.info.get(&r.repo)).collect();
    let stars: u64 = infos.iter().map(|i| i.stars).sum();
    let stars_week: i64 = infos.iter().filter_map(|i| i.stars_since(7)).sum();
    let downloads: u64 = infos.iter().map(|i| i.downloads).sum();
    let kpi = |label: &str, value: String, sub: String, href: Option<String>, class: &str| {
        let inner = format!("<span class=kl>{label}</span><b>{value}</b><span class=ks>{sub}</span>");
        match href {
            Some(h) => format!("<a class=\"kpi {class}\" href=\"{h}\">{inner}</a>"),
            None => format!("<div class=\"kpi {class}\">{inner}</div>"),
        }
    };
    let kpis = [
        kpi("Your turn", turn.to_string(), if turn == 0 { "all answered".into() } else { "waiting for you".into() }, Some(link(GhView::Turn, "")), if turn > 0 { "hot" } else { "" }),
        kpi("Open issues", open_issues.to_string(), format!("{open_prs} pull request{}", if open_prs == 1 { "" } else { "s" }), Some(link(GhView::Open, "")), ""),
        kpi("This week", format!("+{new_week}"), format!("{closed_week} closed"), None, ""),
        kpi(
            "Stars",
            short(stars),
            if infos.iter().any(|i| i.stars_since(7).is_some()) { format!("{stars_week:+} this week") } else { format!("{} forks", short(infos.iter().map(|i| i.forks).sum())) },
            None,
            "",
        ),
        kpi("Downloads", short(downloads), "release files".into(), None, ""),
    ]
    .concat();

    // One line per repository
    let rows: String = t
        .cfg
        .repos
        .iter()
        .map(|r| {
            let info = book.info.get(&r.repo).cloned().unwrap_or_default();
            let mine: Vec<&&Issue> = issues.iter().filter(|i| i.repo.eq_ignore_ascii_case(&r.repo)).collect();
            let repo = mine.first().map(|i| i.repo.clone()).unwrap_or_else(|| r.repo.clone());
            let turn = mine.iter().filter(|i| i.your_turn(&t.me)).count();
            let open = mine.iter().filter(|i| i.open).count();
            let closed = mine.iter().filter(|i| !i.open).count();
            let delta = info.stars_since(7).filter(|d| *d != 0).map(|d| format!("<em class=\"{}\">{d:+}</em>", if d > 0 { "up" } else { "down" })).unwrap_or_default();
            let release = match &info.release {
                Some(rel) => format!(
                    "<a href=\"{u}\" target=_blank rel=noopener class=tag>{tag}</a><small><time data-t={at} data-ago></time> · {ICON_DOWN}{d}</small>",
                    u = esc(&rel.url),
                    tag = esc(&rel.tag),
                    at = rel.at,
                    d = short(info.downloads),
                ),
                None => "<span class=none>No releases</span>".into(),
            };
            let push = if info.pushed > 0 { format!("<time data-t={} data-ago></time>", info.pushed) } else { "<span class=none>…</span>".into() };
            format!(
                "<div class=tr style=\"--tone:{tone}\">\
                   <a class=tproj href=\"{f_open}\"><i></i><span><b>{name}</b><small>{repo_e}</small>{desc}</span></a>\
                   <span class=\"td star\" data-l=Stars>{ICON_STARS}{stars}{delta}</span>\
                   <span class=td data-l=Forks>{forks}</span>\
                   <a class=\"td n{hot}\" data-l=\"Your turn\" href=\"{f_turn}\">{turn}</a>\
                   <a class=\"td n\" data-l=Open href=\"{f_open}\">{open}</a>\
                   <a class=\"td n\" data-l=Closed href=\"{f_closed}\">{closed}</a>\
                   <span class=\"td rel\" data-l=\"Latest release\">{release}</span>\
                   <span class=td data-l=\"Last push\">{push}</span>\
                   <a class=tgh href=\"https://github.com/{repo_e}\" target=_blank rel=noopener title=\"Open on GitHub\">{ICON_EXT}</a>\
                 </div>",
                tone = t.tone(&r.repo),
                name = esc(&t.name(&r.repo)),
                repo_e = esc(&repo),
                desc = if info.description.is_empty() { String::new() } else { format!("<small class=desc>{}</small>", esc(&info.description)) },
                stars = short(info.stars),
                forks = short(info.forks),
                hot = if turn > 0 { " hot" } else { "" },
                f_turn = link(GhView::Turn, &repo),
                f_open = link(GhView::Open, &repo),
                f_closed = link(GhView::Closed, &repo),
            )
        })
        .collect();

    // What happened lately: opened, answered, closed
    let mut events: Vec<(u64, &str, String, &Issue)> = Vec::new();
    for i in &issues {
        events.push((i.created, "opened", i.author.clone(), i));
        if let Some(l) = &i.last {
            events.push((l.at, "commented on", l.who.clone(), i));
        }
        if i.closed > 0 {
            events.push((i.closed, if i.reason.as_deref() == Some("merged") { "merged" } else { "closed" }, String::new(), i));
        }
    }
    events.sort_by_key(|e| std::cmp::Reverse(e.0));
    let feed: String = events
        .iter()
        .take(8)
        .map(|(at, what, who, i)| {
            let (lead, whom) = if who.is_empty() {
                ("<span class=\"av sys\">✓</span>".to_string(), String::new())
            } else {
                (avatar(who, &t.me), format!("<b>{}</b> ", esc(if who.eq_ignore_ascii_case(&t.me) { "You" } else { who })))
            };
            format!(
                "<li style=\"--tone:{tone}\">{lead}<a href=\"{href}\" target=_blank rel=noopener class=ev><span class=evt>{whom}{what} <span class=num>#{n}</span> {title}</span>\
                 <span class=evm><span class=\"pill repo\">{name}</span><time data-t={at} data-ago></time></span></a></li>",
                tone = t.tone(&i.repo),
                href = esc(&gh_link(i, token)),
                n = i.number,
                title = esc(&i.title),
                name = esc(&t.name(&i.repo)),
            )
        })
        .collect();
    format!(
        "<div class=ghover><header class=ghhead><div><h1>GitHub</h1><div class=sync>{status}</div></div>{check}</header>{error}\
         <div class=kpis>{kpis}</div>\
         <section class=box><h3>Projects</h3><div class=rtable>\
           <div class=\"tr th\"><span>Project</span><span>Stars</span><span>Forks</span><span>Your turn</span><span>Open</span><span>Closed</span><span>Latest release</span><span>Last push</span><span></span></div>\
           {rows}</div></section>\
         <section class=box><h3>Recent activity</h3><ol class=feed>{feed}</ol></section>\
         <p class=hint>Clicking an issue opens it on GitHub and marks it seen. \"Your turn\": open, and the last word is not yours. Stars and releases are checked every hour.</p></div>"
    )
}

pub fn page(all: &[Stored], blocked: &Blocked, gh: Option<(&Tracker, &Book)>, query: &Query, token: &str) -> String {
    let gh_view = gh.and(GhView::parse(&query.view));
    let view = query.view();
    let count = |v: View| all.iter().filter(|m| v.shows(m)).count();
    let folders: String = VIEWS
        .iter()
        .map(|&v| {
            let n = if v == View::Blocked { blocked.keys.len() } else { count(v) };
            let strong = matches!(v, View::Unread | View::ToAnswer) && n > 0;
            format!(
                "<a href=\"{href}\" class=\"folder{on}\">{icon}<span>{label}</span><span class=\"n{strong}\">{n}</span></a>",
                href = esc(&Query { view: v.key().into(), ..Default::default() }.link(&[])),
                on = if v == view && gh_view.is_none() { " on" } else { "" },
                icon = v.icon(),
                label = v.label(),
                strong = if strong { " strong" } else { "" },
            )
        })
        .collect();
    let unread = count(View::Unread);
    let (gh_folders, gh_turn, gh_unread) = match gh {
        Some((t, book)) => {
            let n = |v: GhView| book.issues.values().filter(|i| v.shows(i, &t.me)).count();
            let html: String = GH_VIEWS
                .iter()
                .map(|&v| {
                    let c = n(v);
                    format!(
                        "<a href=\"{href}\" class=\"folder{on}\">{icon}<span>{label}</span><span class=\"n{strong}\">{c}</span></a>",
                        href = esc(&Query { view: v.key().into(), ..Default::default() }.link(&[])),
                        on = if Some(v) == gh_view { " on" } else { "" },
                        icon = v.icon(),
                        label = v.label(),
                        strong = if v == GhView::Turn && c > 0 { " strong" } else { "" },
                    )
                })
                .collect();
            (html, n(GhView::Turn), book.issues.values().filter(|i| i.unread(&t.me)).count())
        }
        None => (String::new(), 0, 0),
    };
    let sections = if gh.is_some() {
        let tab = |href: &str, on: bool, icon: &str, label: &str, n: usize| {
            format!(
                "<a href=\"{href}\" class=\"{}\">{icon}<span>{label}</span>{}</a>",
                if on { "on" } else { "" },
                if n > 0 { format!("<span class=n>{n}</span>") } else { String::new() }
            )
        };
        format!(
            "<div class=switch>{}{}</div>\
             <div class=\"sect{mail_on}\"><h4 class=sh>Mail</h4><nav>{folders}</nav></div>\
             <div class=\"sect{gh_on}\"><h4 class=sh>GitHub</h4><nav>{gh_folders}</nav></div>",
            tab("/?view=inbox", gh_view.is_none(), ICON_INBOX, "Mail", unread),
            tab("/?view=gh-turn", gh_view.is_some(), ICON_ISSUE, "GitHub", gh_turn),
            mail_on = if gh_view.is_none() { " cur" } else { "" },
            gh_on = if gh_view.is_some() { " cur" } else { "" },
        )
    } else {
        format!("<div class=\"sect cur\"><nav>{folders}</nav></div>")
    };

    let (list, right, head, headtool, shown_n, search) = match (gh, gh_view) {
        (Some((t, book)), Some(v)) => {
            let mut shown: Vec<&Issue> = book.issues.values().filter(|i| v.shows(i, &t.me) && query.matches_issue(i, &t.name(&i.repo))).collect();
            if v == GhView::Closed {
                shown.sort_by_key(|i| std::cmp::Reverse(i.updated));
            } else {
                shown.sort_by_key(|i| std::cmp::Reverse(i.last_word().1));
            }
            // A chip per repository, with how many of this folder are in it
            let in_view = |repo: &str| book.issues.values().filter(|i| v.shows(i, &t.me) && i.repo.eq_ignore_ascii_case(repo)).count();
            let all_n = book.issues.values().filter(|i| v.shows(i, &t.me)).count();
            let mut chips = format!(
                "<a href=\"{}\" class=\"chip{}\">All <span>{all_n}</span></a>",
                esc(&query.link(&[("repo", "")])),
                if query.repo.is_empty() { " on" } else { "" }
            );
            for r in &t.cfg.repos {
                let repo = book.issues.values().find(|i| i.repo.eq_ignore_ascii_case(&r.repo)).map(|i| i.repo.clone()).unwrap_or_else(|| r.repo.clone());
                let on = query.repo == repo;
                chips += &format!(
                    "<a href=\"{}\" class=\"chip repo{}\" style=\"--tone:{}\"><i></i>{} <span>{}</span></a>",
                    esc(&query.link(&[("repo", if on { "" } else { &repo })])),
                    if on { " on" } else { "" },
                    t.tone(&r.repo),
                    esc(&t.name(&r.repo)),
                    in_view(&repo)
                );
            }
            let rows: String = if shown.is_empty() {
                format!("<p class=empty>{}</p>", if v == GhView::Turn { "Nothing waits for you." } else { "Nothing here." })
            } else {
                shown.iter().map(|i| gh_row(i, t, token)).collect()
            };
            let bar = if shown.iter().any(|i| i.unread(&t.me)) {
                format!("<span class=headtool>{}</span>", button(token, &query.link(&[]), &query.repo, "ghseen", "Mark all seen", ICON_CHECK, ""))
            } else {
                String::new()
            };
            (
                format!("<div class=repochips>{chips}</div>{rows}"),
                gh_overview(t, book, query, token),
                v.label(),
                bar,
                shown.len(),
                "Search issues",
            )
        }
        _ => {
            let open = all.iter().find(|m| m.id == query.id);
            if view == View::Blocked {
                let rows: String = if blocked.keys.is_empty() {
                    "<p class=empty>Nobody is blocked.</p>".into()
                } else {
                    blocked.keys.iter().map(|k| format!("<div class=blockrow><code>{}</code>{}</div>", esc(k), button(token, &query.link(&[]), k, "unblock", "Unblock", ICON_BAN, ""))).collect()
                };
                (rows, "<div class=placeholder>Blocked senders are told their messages were sent, and the messages are dropped.</div>".to_string(), view.label(), String::new(), blocked.keys.len(), "Search messages and answers")
            } else {
                let shown: Vec<&Stored> = all.iter().filter(|m| view.shows(m) && query.matches(m)).collect();
                let rows: String = if shown.is_empty() {
                    "<p class=empty>Nothing here.</p>".into()
                } else {
                    shown.iter().map(|m| row(m, query, open.is_some_and(|o| o.id == m.id))).collect()
                };
                let bar = if view == View::Unread && !shown.is_empty() {
                    format!("<div class=listbar>{}</div>", button(token, &query.link(&[]), "", "allread", "Mark all read", ICON_CHECK, ""))
                } else {
                    String::new()
                };
                let right = match open {
                    Some(m) => detail(m, all, token, query, blocked),
                    None => format!("<div class=placeholder>{ICON_INBOX}<p>Choose a message to read it.</p></div>"),
                };
                (format!("{bar}{rows}"), right, view.label(), String::new(), shown.len(), "Search messages and answers")
            }
        }
    };
    // Kinds and games to narrow the mail, from the messages there are
    let filters = if gh_view.is_some() {
        String::new()
    } else {
        let mut abouts: Vec<(String, String)> = Vec::new();
        for m in all {
            let k = about_key(m);
            if !abouts.iter().any(|(a, _)| *a == k) {
                abouts.push((k, about_label(m)));
            }
        }
        abouts.sort_by(|a, b| a.1.cmp(&b.1));
        let chip = |param: &str, value: &str, label: &str, on: bool| {
            format!(
                "<a href=\"{}\" class=\"chip{}\">{}</a>",
                esc(&query.link(&[(param, if on { "" } else { value }), ("id", "")])),
                if on { " on" } else { "" },
                esc(label)
            )
        };
        let kinds: String = [("talk", "Contact"), ("idea", "Ideas"), ("recomp", "Recomps")].iter().map(|(k, l)| chip("kind", k, l, query.kind == *k)).collect();
        let games: String = abouts.iter().map(|(k, l)| chip("about", k, l, query.about == *k)).collect();
        format!("<div class=filters><h4>Kind</h4><div class=chips>{kinds}</div><h4>About</h4><div class=chips>{games}</div></div>")
    };
    let reading = gh_view.is_none() && all.iter().any(|m| m.id == query.id);
    let badge = unread + gh_unread;
    format!(
        "<!doctype html><html lang=en><head><meta charset=utf-8><meta name=viewport content=\"width=device-width,initial-scale=1\">\
         <title>{title}</title><style>{STYLE}</style></head><body class=\"{state}\">\
         <aside class=side><div class=brand><span class=logo>{ICON_INBOX}</span><b>Nico inbox</b></div>\
           {sections}{filters}</aside>\
         <section class=list><form class=search method=get action=/>\
           <input type=hidden name=view value=\"{viewkey}\"><input type=hidden name=kind value=\"{kind}\"><input type=hidden name=about value=\"{about}\"><input type=hidden name=repo value=\"{repo}\">\
           {ICON_SEARCH}<input type=search name=q value=\"{q}\" placeholder=\"{search}\"></form>\
           <div class=listhead><h2>{head}</h2><span class=dim>{shown_n}</span>{headtool}</div>\
           <div class=rows>{list}</div></section>\
         <main class=pane>{right}</main>\
         <script>{SCRIPT}</script></body></html>",
        title = if badge > 0 { format!("({badge}) Nico inbox") } else { "Nico inbox".into() },
        state = if gh_view.is_some() { "gh" } else if reading { "reading" } else { "" },
        viewkey = gh_view.map(|v| v.key()).unwrap_or(view.key()),
        kind = esc(&query.kind),
        about = esc(&query.about),
        repo = esc(&query.repo),
        q = esc(&query.q),
    )
}

const SCRIPT: &str = r#"
const fmt=(t,short)=>{const d=new Date(t*1000),now=new Date();
 if(short){if(d.toDateString()===now.toDateString())return d.toLocaleTimeString([],{hour:'2-digit',minute:'2-digit'});
  return d.toLocaleDateString([],d.getFullYear()===now.getFullYear()?{day:'numeric',month:'short'}:{day:'numeric',month:'short',year:'numeric'});}
 return d.toLocaleString([],{dateStyle:'medium',timeStyle:'short'});};
const ago=t=>{const s=Math.max(0,Date.now()/1000-t);if(s<60)return'just now';if(s<3600)return Math.round(s/60)+' min ago';if(s<86400)return Math.round(s/3600)+' h ago';if(s<30*86400){const d=Math.round(s/86400);return d+(d==1?' day ago':' days ago');}return fmt(t,true);};
for(const t of document.querySelectorAll('time[data-t]'))t.textContent=t.hasAttribute('data-ago')?ago(+t.dataset.t):fmt(+t.dataset.t,t.hasAttribute('data-short'));
document.querySelector('.row.on')?.scrollIntoView({block:'nearest'});
// An issue opens on GitHub in another tab: seen here at once, and the page
// catches up when you come back to it
let away=false;
for(const a of document.querySelectorAll('a[href^="/gh?"]'))a.addEventListener('click',()=>{a.classList.remove('unread');away=true;});
document.addEventListener('visibilitychange',()=>{if(!document.hidden&&away)location.reload();});
if(document.querySelector('.spin'))setTimeout(()=>location.reload(),4000);
document.addEventListener('keydown',e=>{if(e.target.closest('input,textarea'))return;
 const rows=[...document.querySelectorAll('.row:not(.gh)')],i=rows.findIndex(r=>r.classList.contains('on'));
 if(e.key==='j'&&rows[i+1])location=rows[i+1].href;if(e.key==='k'&&i>0)location=rows[i-1].href;
 if(e.key==='/'){e.preventDefault();document.querySelector('.search input[type=search]').focus();}});
"#;

const ICON_INBOX: &str = r#"<svg viewBox="0 0 24 24"><path d="M3 13l3-8h12l3 8v5a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2z"/><path d="M3 13h5l1.5 2.5h5L16 13h5"/></svg>"#;
const ICON_DOT: &str = r#"<svg viewBox="0 0 24 24"><circle cx="12" cy="12" r="4.5" fill="currentColor"/></svg>"#;
const ICON_STAR: &str = r#"<svg viewBox="0 0 24 24"><path d="M12 3.5l2.6 5.400 5.900.8-4.300 4.100 1 5.800L12 16.800 6.800 19.600l1-5.800L3.500 9.700l5.900-.8z"/></svg>"#;
const ICON_REPLY: &str = r#"<svg viewBox="0 0 24 24"><path d="M10 6L4 12l6 6"/><path d="M4 12h10a6 6 0 0 1 6 6v1"/></svg>"#;
const ICON_CHECK: &str = r#"<svg viewBox="0 0 24 24"><path d="M5 12.5l4.500 4.500L19 7"/></svg>"#;
const ICON_FLAG: &str = r#"<svg viewBox="0 0 24 24"><path d="M5 21V4M5 4h11l-2 4 2 4H5"/></svg>"#;
const ICON_ARCHIVE: &str = r#"<svg viewBox="0 0 24 24"><rect x="3" y="4" width="18" height="4" rx="1"/><path d="M5 8v11a1 1 0 0 0 1 1h12a1 1 0 0 0 1-1V8M10 12h4"/></svg>"#;
const ICON_BAN: &str = r#"<svg viewBox="0 0 24 24"><circle cx="12" cy="12" r="8.500"/><path d="M6 6l12 12"/></svg>"#;
const ICON_TRASH: &str = r#"<svg viewBox="0 0 24 24"><path d="M4 7h16M10 11v6M14 11v6M6 7l1 13h10l1-13M9 7V4h6v3"/></svg>"#;
const ICON_SEND: &str = r#"<svg viewBox="0 0 24 24"><path d="M21 3L10 14M21 3l-7 18-4-7-7-4z"/></svg>"#;
const ICON_SEARCH: &str = r#"<svg viewBox="0 0 24 24"><circle cx="11" cy="11" r="7"/><path d="M20 20l-4-4"/></svg>"#;
const ICON_ISSUE: &str = r#"<svg viewBox="0 0 24 24"><circle cx="12" cy="12" r="8.500"/><circle cx="12" cy="12" r="1.600" fill="currentColor"/></svg>"#;
const ICON_DONE: &str = r#"<svg viewBox="0 0 24 24"><circle cx="12" cy="12" r="8.500"/><path d="M8.300 12.300l2.500 2.500 5-5"/></svg>"#;
const ICON_SKIP: &str = r#"<svg viewBox="0 0 24 24"><circle cx="12" cy="12" r="8.500"/><path d="M6.200 17.800L17.800 6.200"/></svg>"#;
const ICON_PR: &str = r#"<svg viewBox="0 0 24 24"><circle cx="6" cy="5.500" r="2.200"/><circle cx="6" cy="18.500" r="2.200"/><circle cx="18" cy="18.500" r="2.200"/><path d="M6 7.700v8.600M18 16.300V9a3 3 0 0 0-3-3h-4M13 3.500L10.500 6 13 8.500"/></svg>"#;
const ICON_MERGED: &str = r#"<svg viewBox="0 0 24 24"><circle cx="6" cy="5.500" r="2.200"/><circle cx="6" cy="18.500" r="2.200"/><circle cx="18" cy="12" r="2.200"/><path d="M6 7.700v8.600M6 7.700c0 3 2.500 4.300 9.800 4.300"/></svg>"#;
const ICON_CLOCK: &str = r#"<svg viewBox="0 0 24 24"><circle cx="12" cy="12" r="8.500"/><path d="M12 7.500V12l3 2"/></svg>"#;
const ICON_COMMENT: &str = r#"<svg viewBox="0 0 24 24"><path d="M4 5h16v11H9l-5 4z"/></svg>"#;
const ICON_EXT: &str = r#"<svg viewBox="0 0 24 24"><path d="M14 4h6v6M20 4l-9 9M18 14v5a1 1 0 0 1-1 1H5a1 1 0 0 1-1-1V7a1 1 0 0 1 1-1h5"/></svg>"#;
const ICON_REFRESH: &str = r#"<svg viewBox="0 0 24 24"><path d="M20 11a8 8 0 0 0-14.500-4.500M4 5v4h4M4 13a8 8 0 0 0 14.500 4.500M20 19v-4h-4"/></svg>"#;
const ICON_STARS: &str = r#"<svg viewBox="0 0 24 24"><path d="M12 3.500l2.600 5.400 5.900.8-4.300 4.100 1 5.800L12 16.800 6.800 19.600l1-5.800L3.500 9.700l5.900-.8z"/></svg>"#;
const ICON_DOWN: &str = r#"<svg viewBox="0 0 24 24"><path d="M12 4v11M7 10.500l5 5 5-5M5 20h14"/></svg>"#;
const ICON_BACK: &str = r#"<svg viewBox="0 0 24 24"><path d="M15 5l-7 7 7 7"/></svg>"#;

const STYLE: &str = r#"
:root{--bg:#0b0f19;--side:#0e1320;--surface:#131a2a;--raise:#18213a;--line:#222c44;--line2:#2d3a5a;--text:#e8ecf5;--dim:#8a94ab;--accent:#4f8cff;--good:#3ddc97;--bad:#ff6b6b;--warn:#ffb84d;--idea:255,184,77;--recomp:167,128,255;--talk:61,220,151}
*{box-sizing:border-box}html,body{height:100%}
body{margin:0;background:var(--bg);color:var(--text);font:14px/1.5 "Segoe UI Variable Text","Segoe UI",Inter,system-ui,sans-serif;display:grid;grid-template-columns:220px minmax(300px,400px) 1fr;overflow:hidden}
svg{width:16px;height:16px;fill:none;stroke:currentColor;stroke-width:1.8;stroke-linecap:round;stroke-linejoin:round;flex:none}
a{color:inherit;text-decoration:none}.dim{color:var(--dim)}code{font:12px ui-monospace,Consolas,monospace;color:var(--dim)}
.side{background:var(--side);border-right:1px solid var(--line);padding:18px 12px;overflow-y:auto;overflow-x:hidden;min-width:0}
.brand{display:flex;align-items:center;gap:10px;padding:0 8px 18px;font-size:16px}.logo{width:30px;height:30px;border-radius:9px;display:grid;place-items:center;background:linear-gradient(135deg,#4f8cff,#7a5cff);color:#fff}.logo svg{width:17px;height:17px}
nav{display:grid;gap:2px}.folder{display:flex;align-items:center;gap:10px;padding:8px 10px;border-radius:9px;color:var(--dim)}
.folder:hover{background:rgba(255,255,255,.04);color:var(--text)}.folder.on{background:rgba(79,140,255,.15);color:#fff}.folder.on svg{color:var(--accent)}
.folder .n{margin-left:auto;font-size:12px;opacity:.7}.folder .n.strong{opacity:1;color:#fff;background:var(--accent);border-radius:999px;padding:0 7px;font-weight:600}
.filters{margin-top:22px;padding:0 4px}.filters h4{margin:14px 6px 8px;font-size:11px;letter-spacing:.08em;text-transform:uppercase;color:var(--dim);font-weight:600}
.chips{display:flex;flex-wrap:wrap;gap:6px}.chip{font-size:12.5px;padding:3px 10px;border-radius:999px;border:1px solid var(--line2);color:var(--dim)}.chip:hover{color:var(--text)}.chip.on{background:var(--accent);border-color:var(--accent);color:#fff}
.list{border-right:1px solid var(--line);display:flex;flex-direction:column;min-height:0;background:var(--bg)}
.search{display:flex;align-items:center;gap:8px;margin:14px 14px 6px;padding:0 12px;height:38px;border-radius:10px;background:var(--surface);border:1px solid var(--line);color:var(--dim)}
.search:focus-within{border-color:var(--accent)}.search input{flex:1;background:none;border:0;outline:0;color:var(--text);font:inherit}
.listhead{display:flex;align-items:baseline;gap:8px;padding:8px 18px 8px}.listhead h2{margin:0;font-size:17px}
.listbar{display:flex;justify-content:flex-end;padding:0 14px 6px}
.rows{overflow-y:auto;flex:1;padding:0 8px 20px}
.row{display:flex;gap:10px;padding:11px 10px;border-radius:11px;margin-bottom:2px;border:1px solid transparent}
.row:hover{background:rgba(255,255,255,.03)}.row.on{background:var(--raise);border-color:var(--line2)}
.dot{width:8px;height:8px;border-radius:50%;margin-top:7px;flex:none}.row.unread .dot{background:var(--accent);box-shadow:0 0 0 3px rgba(79,140,255,.18)}
.rmain{min-width:0;flex:1;display:grid;grid-template-columns:minmax(0,1fr);gap:2px}.rtop{display:flex;align-items:center;gap:6px;min-width:0}.rtop svg,.rtop .mark{flex:none}
.rtitle{min-width:0;overflow:hidden;text-overflow:ellipsis;white-space:nowrap;color:var(--dim)}.row.unread .rtitle{color:var(--text);font-weight:600}
.rtop time{margin-left:auto;font-size:12px;color:var(--dim);white-space:nowrap}
.rsub{display:flex;align-items:center;gap:7px;font-size:12px;color:var(--dim)}
.rsnip{font-size:12.5px;color:var(--dim);overflow:hidden;text-overflow:ellipsis;white-space:nowrap;opacity:.8}
.pill{font-size:11px;font-weight:600;padding:0 7px;border-radius:6px;color:rgb(var(--tone));background:rgba(var(--tone),.13);border:1px solid rgba(var(--tone),.3);--tone:79,140,255}
.pill.idea,.detail.idea{--tone:var(--idea)}.pill.recomp,.detail.recomp{--tone:var(--recomp)}.pill.talk,.detail.talk{--tone:var(--talk)}
.mark svg{width:14px;height:14px}.mark.star{color:var(--warn)}.mark.star svg{fill:currentColor}.mark.warn{color:var(--warn)}
.state{display:inline-flex;align-items:center;gap:3px;margin-left:auto}.state svg{width:14px;height:14px}.state.answered{color:var(--accent)}.state.read{color:var(--good)}.state b{font-weight:400;font-size:13px}
.empty{color:var(--dim);text-align:center;padding:40px 0}
.pane{overflow-y:auto;min-width:0}
.placeholder{height:100%;display:grid;place-content:center;justify-items:center;gap:10px;color:var(--dim);padding:30px;text-align:center}.placeholder svg{width:42px;height:42px;opacity:.5}
.detail{max-width:860px;margin:0 auto;padding:18px 34px 60px}
.back{display:none;align-items:center;gap:4px;color:var(--accent);margin-bottom:8px}
.toolbar{display:flex;flex-wrap:wrap;gap:6px;padding-bottom:14px;border-bottom:1px solid var(--line);position:sticky;top:0;background:var(--bg);z-index:2;padding-top:4px}
form{margin:0}
.tool{display:inline-flex;align-items:center;gap:7px;font:inherit;font-size:13px;color:var(--text);background:var(--surface);border:1px solid var(--line);border-radius:9px;padding:6px 11px;cursor:pointer}
.tool:hover{border-color:var(--line2);background:var(--raise)}.tool.starred{color:var(--warn);border-color:rgba(255,184,77,.45)}.tool.starred svg{fill:currentColor}
.tool.warn{color:var(--warn)}.tool.bad{color:var(--bad)}
.detail header{padding:20px 0 6px}.dtags{display:flex;align-items:center;gap:8px;flex-wrap:wrap;font-size:13px;color:var(--dim)}
.flag{display:inline-flex;align-items:center;gap:4px;color:var(--warn);border:1px solid rgba(255,184,77,.45);padding:0 7px;border-radius:6px;font-size:12px}.flag svg{width:12px;height:12px}
.detail h1{font-size:24px;line-height:1.25;margin:10px 0 4px}.meta{color:var(--dim);font-size:13px}
.body{font-size:15.5px;line-height:1.65;margin:16px 0;padding-left:14px;border-left:3px solid rgba(var(--tone),.6)}.body p{margin:0 0 10px;overflow-wrap:anywhere}
.contact{margin:12px 0;font-size:14px}
.inreply{display:flex;align-items:center;gap:8px;margin:0 0 12px;padding:8px 12px;border:1px solid var(--line);border-radius:10px;background:var(--surface);font-size:13px;color:var(--text);text-decoration:none}.inreply svg{width:16px;height:16px;flex:none;color:var(--dim)}a.inreply:hover{border-color:var(--line2)}
.specs{display:grid;grid-template-columns:max-content 1fr;gap:3px 18px;font-size:13px;margin:16px 0 8px;padding:12px 14px;border-radius:11px;background:var(--surface);border:1px solid var(--line)}.specs dt{color:var(--dim)}.specs dd{margin:0}
.sender{font-size:12px;color:var(--dim)}
.answer{margin-top:24px;padding-top:18px;border-top:1px solid var(--line)}.answer h3{margin:0 0 10px;font-size:13px;letter-spacing:.06em;text-transform:uppercase;color:var(--dim)}
.compose textarea{width:100%;min-height:120px;resize:vertical;font:inherit;font-size:14.5px;color:var(--text);background:var(--surface);border:1px solid var(--line);border-radius:12px;padding:12px 14px}
.compose textarea:focus{outline:none;border-color:var(--accent)}.crow{display:flex;align-items:center;gap:10px;margin-top:10px;font-size:12.5px}.crow .btn{margin-left:auto}
.btn{display:inline-flex;align-items:center;gap:8px;font:inherit;font-weight:600;font-size:13.5px;border-radius:10px;padding:8px 14px;cursor:pointer;border:1px solid var(--line);background:var(--surface);color:var(--text)}
.btn.primary{background:var(--accent);border-color:var(--accent);color:#fff}.btn.primary:hover{filter:brightness(1.1)}.btn.ghost{background:none}.btn.bad{color:var(--bad)}
.sent{display:flex;align-items:flex-end;gap:10px}.bubble{flex:1;padding:12px 16px;border-radius:14px 14px 4px 14px;background:rgba(61,220,151,.1);border:1px solid rgba(61,220,151,.35)}.bubble p{margin:0 0 8px;overflow-wrap:anywhere}.bubble p:last-child{margin:0}
.reaction{font-size:30px;line-height:1;padding:4px 6px;border-radius:12px;background:var(--surface);border:1px solid var(--line)}
.track{list-style:none;display:flex;gap:6px;flex-wrap:wrap;padding:0;margin:12px 0 0}.track li{display:flex;align-items:center;gap:6px;font-size:12.5px;color:var(--dim);padding:4px 10px;border-radius:999px;border:1px solid var(--line)}
.track li.done{color:var(--good);border-color:rgba(61,220,151,.35)}.track li time{color:var(--dim)}.track li time:empty{display:none}.track svg{width:13px;height:13px}
.ring{width:9px;height:9px;border-radius:50%;border:1.5px solid var(--dim)}
.hint{font-size:13px;margin:10px 0 0}.hint.ok{color:var(--good)}
.answer details{margin-top:14px}.answer summary{cursor:pointer;color:var(--accent);font-size:13px}.answer details .compose{margin-top:10px}
.aend{display:flex;justify-content:flex-end;margin-top:10px}
.blockrow{display:flex;align-items:center;justify-content:space-between;gap:10px;background:var(--surface);border:1px solid var(--line);border-radius:10px;padding:8px 12px;margin:0 6px 8px}
.headtool{margin-left:auto}.headtool .tool{padding:4px 10px;font-size:12.5px}
.av{width:30px;height:30px;flex:none;border-radius:50%;display:grid;place-items:center;font-size:11px;font-weight:700;letter-spacing:.02em;color:hsl(var(--h) 75% 84%);background:hsl(var(--h) 40% 23%);border:1px solid hsl(var(--h) 40% 33%)}
.av.me{color:#fff;background:linear-gradient(135deg,#4f8cff,#7a5cff);border-color:transparent}.av.sys{color:#a780ff;background:rgba(167,128,255,.14);border-color:rgba(167,128,255,.35);font-size:12px}
.turn.late{color:var(--warn);background:rgba(255,184,77,.13)}
.kpis{display:grid;grid-template-columns:repeat(auto-fit,minmax(100px,1fr));gap:10px;margin-top:18px}
.kpi{display:grid;gap:3px;padding:12px 14px;border-radius:12px;background:var(--surface);border:1px solid var(--line);min-width:0}a.kpi:hover{border-color:var(--line2)}
.kl{font-size:11px;color:var(--dim);text-transform:uppercase;letter-spacing:.07em;font-weight:600;white-space:nowrap;overflow:hidden;text-overflow:ellipsis}
.kpi b{font-size:25px;font-weight:650;line-height:1.15;font-variant-numeric:tabular-nums}.ks{font-size:12px;color:var(--dim);white-space:nowrap;overflow:hidden;text-overflow:ellipsis}
.kpi.hot{background:linear-gradient(180deg,rgba(79,140,255,.18),rgba(79,140,255,.05));border-color:rgba(79,140,255,.45)}.kpi.hot b{color:#8fb5ff}
.box{margin-top:24px}.box h3{margin:0 0 10px;font-size:12px;letter-spacing:.08em;text-transform:uppercase;color:var(--dim);font-weight:600}
.rtable{border:1px solid var(--line);border-radius:12px;overflow:hidden;background:var(--surface)}
.tr{position:relative;display:grid;grid-template-columns:minmax(150px,2.2fr) 66px 46px 74px 46px 54px minmax(110px,1.2fr) 76px 16px;align-items:center;gap:8px;padding:12px 16px;border-top:1px solid var(--line)}
.tr.th{white-space:nowrap;border-top:0;background:rgba(255,255,255,.025);font-size:10.5px;text-transform:uppercase;letter-spacing:.07em;color:var(--dim);font-weight:600;padding:9px 16px}
.tr:not(.th):hover{background:rgba(255,255,255,.02)}
.tproj{display:flex;gap:11px;align-items:flex-start;min-width:0}.tproj i{width:10px;height:10px;border-radius:3px;background:rgb(var(--tone));margin-top:5px;flex:none;box-shadow:0 0 0 3px rgba(var(--tone),.18)}
.tproj span{display:grid;min-width:0}.tproj b{font-weight:600}.tproj:hover b{color:rgb(var(--tone))}.tproj small{font-size:12px;color:var(--dim);overflow:hidden;text-overflow:ellipsis;white-space:nowrap}.tproj .desc{opacity:.75}
.td{font-variant-numeric:tabular-nums;font-size:13.5px;min-width:0;white-space:nowrap}.td.star svg{width:13px;height:13px;color:var(--warn);fill:currentColor;vertical-align:-1px;margin-right:4px}
.td em{font-style:normal;font-size:11px;font-weight:600;margin-left:5px;color:var(--good)}.td em.down{color:var(--bad)}
.td.n:hover{color:var(--accent)}.td.n.hot{color:var(--accent);font-weight:700}
.td.rel{display:grid}.tag{font-weight:600;font-size:13px;overflow:hidden;text-overflow:ellipsis}.tag:hover{color:var(--accent)}.td.rel small{display:flex;align-items:center;gap:4px;font-size:12px;color:var(--dim)}.td.rel small svg{width:12px;height:12px}
.none{color:var(--dim);font-size:12.5px}.tgh{color:var(--dim);display:flex}.tgh:hover{color:var(--text)}.tgh svg{width:15px;height:15px}
.feed{list-style:none;margin:0;padding:2px 0;border:1px solid var(--line);border-radius:12px;background:var(--surface)}
.feed li{display:flex;gap:11px;align-items:center;padding:9px 16px}.feed li+li{border-top:1px solid var(--line)}.feed .av{width:28px;height:28px;font-size:10.5px}
.ev{flex:1;min-width:0;display:grid;gap:3px}.evt{font-size:13.5px;overflow:hidden;text-overflow:ellipsis;white-space:nowrap;color:var(--dim)}.evt b{color:var(--text);font-weight:600}.ev:hover .evt{color:var(--text)}
.evm{display:flex;align-items:center;gap:8px;font-size:12px;color:var(--dim)}
@container (max-width:720px){.tr.th{display:none}
 .tr{grid-template-columns:repeat(6,minmax(0,1fr));grid-auto-flow:row dense;row-gap:12px;padding:14px 16px}.tproj{grid-column:1/-1;padding-right:26px}.tgh{position:absolute;top:15px;right:16px}
 .td{font-size:15px;font-weight:600}.td::before{content:attr(data-l);display:block;font-size:10.5px;color:var(--dim);font-weight:600;text-transform:uppercase;letter-spacing:.06em;margin-bottom:2px}.td.rel{grid-column:span 4;font-weight:400}.td.rel::before{margin-bottom:0}}
@container (max-width:520px){.kpis{grid-template-columns:repeat(2,minmax(0,1fr))}.kpi b{font-size:21px}.tr{grid-template-columns:repeat(3,minmax(0,1fr))}.td.rel{grid-column:1/-1}.kpis .kpi:last-child:nth-child(odd){grid-column:1/-1}.feed li{padding:9px 12px}}
.switch{display:none}.sh{margin:18px 10px 8px;font-size:11px;letter-spacing:.08em;text-transform:uppercase;color:var(--dim);font-weight:600}.sect:first-of-type .sh{margin-top:0}
.row.gh{position:relative;align-items:flex-start;padding:12px 10px}.row.gh .rmain{gap:4px}
.pill.repo{--tone:inherit;color:rgb(var(--tone));background:rgba(var(--tone),.13);border-color:rgba(var(--tone),.32);white-space:nowrap}
.st{display:inline-flex}.st svg{width:15px;height:15px}.st.open{color:var(--good)}.st.done{color:#a780ff}.st.skip{color:var(--dim)}.st.bad{color:var(--bad)}
.num{font-size:12.5px;color:var(--dim);font-variant-numeric:tabular-nums}
.turn{font-size:11px;font-weight:600;color:var(--accent);background:rgba(79,140,255,.13);border-radius:6px;padding:0 7px;white-space:nowrap}.turn.theirs{color:var(--dim);background:rgba(255,255,255,.05);font-weight:500}
.gtitle{color:var(--dim);line-height:1.35;display:-webkit-box;-webkit-line-clamp:2;-webkit-box-orient:vertical;overflow:hidden;overflow-wrap:anywhere}.row.unread .gtitle{color:var(--text);font-weight:600}
.rlast{font-size:12.5px;color:var(--dim);overflow:hidden;text-overflow:ellipsis;white-space:nowrap}.rlast b{font-weight:600;color:var(--text);opacity:.85;margin-right:5px}.rlast span{opacity:.85}
.rfoot{display:flex;flex-wrap:wrap;align-items:center;gap:5px}.rfoot:empty{display:none}
.label{font-size:11px;padding:0 7px;border-radius:999px;border:1px solid var(--line2);color:var(--dim)}
.cc{display:inline-flex;align-items:center;gap:3px;font-size:11.5px;color:var(--dim);margin-left:auto}.cc svg{width:13px;height:13px}
.ext{color:var(--dim);opacity:0;margin-top:2px;transition:opacity .15s}.row.gh:hover .ext{opacity:1}.row.gh:hover{border-color:var(--line)}
.repochips{display:flex;flex-wrap:wrap;gap:6px;padding:2px 14px 10px}.repochips .chip{display:inline-flex;align-items:center;gap:6px;white-space:nowrap}.repochips .chip span{opacity:.7;font-size:11.5px}
.chip.repo i{width:8px;height:8px;border-radius:50%;background:rgb(var(--tone))}.chip.repo.on{background:rgba(var(--tone),.2);border-color:rgb(var(--tone));color:var(--text)}
.ghover{max-width:1240px;padding:22px 30px 60px;container-type:inline-size}
.ghhead{display:flex;align-items:flex-start;justify-content:space-between;gap:12px;padding-bottom:16px;border-bottom:1px solid var(--line)}.ghhead h1{margin:0;font-size:24px}
.sync{display:flex;align-items:center;gap:7px;color:var(--dim);font-size:13px;margin-top:2px}
.spin{width:12px;height:12px;border-radius:50%;border:2px solid var(--line2);border-top-color:var(--accent);animation:sp 1s linear infinite}@keyframes sp{to{transform:rotate(360deg)}}
.gherr{display:flex;gap:8px;align-items:flex-start;color:var(--warn);background:rgba(255,184,77,.08);border:1px solid rgba(255,184,77,.35);border-radius:10px;padding:9px 12px;margin:14px 0 0;font-size:13px}
.ghover .hint{color:var(--dim);margin-top:18px}
@media (max-width:1100px){.sh{display:none}.sect+.sect{border-top:1px solid var(--line);margin-top:10px;padding-top:10px}.ghover{padding:18px 22px 50px}}
@media (max-width:760px){.switch{display:flex;gap:6px;margin-bottom:8px}.switch a{flex:1;display:flex;align-items:center;justify-content:center;gap:7px;padding:8px;border-radius:10px;border:1px solid var(--line);color:var(--dim);font-weight:600}
 .switch a.on{background:rgba(79,140,255,.15);border-color:rgba(79,140,255,.45);color:#fff}.switch .n{font-size:11px;background:var(--accent);color:#fff;border-radius:999px;padding:0 6px}
 .sect:not(.cur){display:none}.sect+.sect{border:0;margin:0;padding:0}
 .repochips{gap:5px;padding:2px 12px 10px}.repochips .chip{font-size:12px;padding:3px 9px}
 body.gh:not(.reading) .pane{display:block;border-top:1px solid var(--line)}.ghover{padding:16px 14px 40px}.ghhead h1{font-size:20px}
 .headtool .tool span{display:inline}.row.gh{padding:12px 8px}.ext{display:none}.rtop time{font-size:11.5px}}
@media (max-width:1100px){body{grid-template-columns:64px minmax(280px,360px) 1fr}.side{padding:14px 8px}.brand b,.folder span:not(.n),.filters{display:none}.folder{justify-content:center;position:relative}.folder .n{position:absolute;top:2px;right:2px;font-size:10px}.folder .n:not(.strong){display:none}.brand{justify-content:center;padding:0 0 14px}}
@media (max-width:760px){body{display:block;overflow:auto}.side{position:sticky;top:0;z-index:5;padding:8px;border-right:0;border-bottom:1px solid var(--line)}.brand{display:none}nav{display:flex;overflow-x:auto;gap:4px}.folder{flex:none}
 .list{border-right:0}.rows{overflow:visible}body.reading .list{display:none}body:not(.reading) .pane{display:none}.detail{padding:14px 16px 50px}.back{display:inline-flex}.tool span{display:none}.tool{padding:7px 9px}.detail h1{font-size:20px}}
@media (max-width:760px){.side{position:static}nav{flex-wrap:wrap;overflow:visible;gap:6px}.folder{padding:5px 11px;border-radius:999px;gap:6px;border:1px solid var(--line);font-size:13px}.folder svg{width:15px;height:15px}.folder.on{border-color:rgba(79,140,255,.45)}.folder span:not(.n){display:inline;white-space:nowrap}.folder .n{position:static;font-size:11px}.folder .n:not(.strong){display:none}}
"#;
