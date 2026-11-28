//! The notice on the phone, through ntfy. Sent on its own thread: a slow or
//! failing ntfy never holds up the launcher that sent the message.

use crate::config::Ntfy;
use crate::store::Stored;

pub fn kind_name(kind: &str) -> &'static str {
    match kind {
        "idea" => "Idea",
        "recomp" => "Recomp proposal",
        _ => "Message",
    }
}

/// What the message is about, in words: the game's name as the launcher
/// wrote it in the details, or "Launcher".
pub fn about_name(m: &Stored) -> Option<String> {
    match m.message.about.as_deref() {
        None => None,
        Some("launcher") => Some("Launcher".into()),
        Some(id) => Some(m.message.details.get(1).map(|(k, _)| k.clone()).unwrap_or_else(|| id.to_string())),
    }
}

pub fn send(ntfy: Ntfy, m: Stored, log: impl Fn(String) + Send + 'static) {
    std::thread::spawn(move || {
        let title = match about_name(&m) {
            Some(a) => format!("{} · {a}", kind_name(&m.message.kind)),
            None => kind_name(&m.message.kind).to_string(),
        };
        let mut body = m.message.title.clone();
        if let Some(s) = m.message.system.as_deref().filter(|s| !s.is_empty()) {
            body.push_str(&format!(" ({s})"));
        }
        if ntfy.full_text && !m.message.text.is_empty() {
            body.push_str("\n\n");
            body.push_str(&m.message.text);
        }
        let tag = match m.message.kind.as_str() {
            "idea" => "bulb",
            "recomp" => "joystick",
            _ => "speech_balloon",
        };
        let mut tags = vec![tag];
        if !m.flags.is_empty() {
            tags.insert(0, "warning");
        }
        let priority = if m.flags.is_empty() { 3 } else { 2 };
        if let Err(e) = post(&ntfy, &title, &body, &tags, priority, panel_link(&ntfy, &m.id)) {
            log(format!("ntfy failed for {}: {e}", m.id));
        }
    });
}

/// A notice about GitHub: tapping it opens the issue there.
pub struct Notice {
    pub title: String,
    pub body: String,
    pub url: String,
    pub tags: Vec<&'static str>,
}

/// New issues and comments on GitHub. Past five at once (a long time
/// offline), one notice says how many more there are.
pub fn github(ntfy: Ntfy, notices: Vec<Notice>, log: impl Fn(String) + Send + 'static) {
    std::thread::spawn(move || {
        let more = notices.len().saturating_sub(5);
        for n in notices.iter().take(5) {
            if let Err(e) = post(&ntfy, &n.title, &n.body, &n.tags, 3, Some(n.url.clone())) {
                log(format!("ntfy failed for {}: {e}", n.url));
            }
        }
        if more > 0 {
            let _ = post(&ntfy, "GitHub", &format!("And {more} more: see the panel."), &["bell"], 3, panel_link(&ntfy, ""));
        }
    });
}

fn panel_link(ntfy: &Ntfy, id: &str) -> Option<String> {
    ntfy.click.as_ref().map(|c| if id.is_empty() { c.clone() } else { format!("{}#{}", c.trim_end_matches('#'), id) })
}

/// A quiet notice that the user read an answer, with the emoji they sent.
pub fn read(ntfy: Ntfy, m: Stored, log: impl Fn(String) + Send + 'static) {
    std::thread::spawn(move || {
        let reaction = m.reply.as_ref().and_then(|r| r.reaction.clone());
        let title = match &reaction {
            Some(e) => format!("{e} Your answer was read"),
            None => "Your answer was read".to_string(),
        };
        if let Err(e) = post(&ntfy, &title, &m.message.title, &["white_check_mark"], 2, panel_link(&ntfy, &m.id)) {
            log(format!("ntfy failed for {}: {e}", m.id));
        }
    });
}

fn post(ntfy: &Ntfy, title: &str, body: &str, tags: &[&str], priority: u8, click: Option<String>) -> Result<(), String> {
    // Published as JSON: titles with accents or "·" do not fit in HTTP headers
    let (server, topic) = ntfy.url.trim_end_matches('/').rsplit_once('/').unwrap_or(("https://ntfy.sh", &ntfy.url));
    let mut json = serde_json::json!({
        "topic": topic,
        "title": title,
        "message": body,
        "tags": tags,
        "priority": priority,
    });
    if let Some(click) = click {
        json["click"] = click.into();
    }
    let mut req = ureq::post(server).timeout(std::time::Duration::from_secs(20));
    if let Some(token) = ntfy.token.as_deref().filter(|t| !t.is_empty()) {
        req = req.set("Authorization", &format!("Bearer {token}"));
    }
    req.send_json(json).map(|_| ()).map_err(|e| e.to_string())
}
