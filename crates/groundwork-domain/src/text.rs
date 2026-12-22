//! Small text rules: slugs and articles for the documents, dates and verbs for the answers.

/// `"Asset details"` → `"asset-details"`: lowercase letters and digits, joined by single dashes.
pub fn slug(text: &str) -> String {
    let mut out = String::new();
    let mut dash = false;
    for c in text.chars().flat_map(char::to_lowercase) {
        if c.is_ascii_alphanumeric() {
            if dash && !out.is_empty() {
                out.push('-');
            }
            dash = false;
            out.push(c);
        } else {
            dash = true;
        }
    }
    out
}

/// `"engineer"` → `"an engineer"`; a text that already starts with an article is kept.
pub fn article(text: &str) -> String {
    let lower = text.to_lowercase();
    if ["a ", "an ", "the "].iter().any(|a| lower.starts_with(a)) {
        return text.to_string();
    }
    let vowel = lower.chars().next().is_some_and(|c| "aeiou".contains(c));
    format!("{} {text}", if vowel { "an" } else { "a" })
}

/// `"Processing worker"` → `"PW"`: the initials, for a node in a diagram.
pub fn initials(text: &str) -> String {
    let s: String = text.split_whitespace().filter_map(|w| w.chars().next()).flat_map(char::to_uppercase).collect();
    if s.is_empty() { "A".to_string() } else { s }
}

/// `"lab"` → `"Lab"`, `"field-app"` → `"Field App"`.
pub fn title(text: &str) -> String {
    text.split(['-', '_', ' '])
        .filter(|w| !w.is_empty())
        .map(|w| {
            let mut c = w.chars();
            c.next().map(|f| f.to_uppercase().collect::<String>() + c.as_str()).unwrap_or_default()
        })
        .collect::<Vec<_>>()
        .join(" ")
}

/// `2027-02-28`: a real day, written as YYYY-MM-DD.
pub fn is_date(text: &str) -> bool {
    let parts: Vec<&str> = text.split('-').collect();
    let [y, m, d] = parts[..] else { return false };
    if y.len() != 4 || m.len() != 2 || d.len() != 2 || !text.chars().all(|c| c.is_ascii_digit() || c == '-') {
        return false;
    }
    let (Ok(y), Ok(m), Ok(d)) = (y.parse::<u32>(), m.parse::<u32>(), d.parse::<u32>()) else { return false };
    let leap = (y % 4 == 0 && y % 100 != 0) || y % 400 == 0;
    let days = match m {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 if leap => 29,
        2 => 28,
        _ => return false,
    };
    (1..=days).contains(&d)
}

/// Verbs that describe what someone does with an application. A word in another form (`books`,
/// `booked`, `replies`) counts too; a word ending in `s` is taken as a verb even when it's not listed.
const VERBS: &[&str] = &[
    "accept",
    "access",
    "add",
    "adjust",
    "analyse",
    "analyze",
    "annotate",
    "answer",
    "approve",
    "archive",
    "ask",
    "assign",
    "attach",
    "authenticate",
    "book",
    "bookmark",
    "browse",
    "build",
    "buy",
    "calculate",
    "call",
    "cancel",
    "change",
    "chat",
    "check",
    "checkout",
    "choose",
    "click",
    "close",
    "collect",
    "comment",
    "compare",
    "complete",
    "configure",
    "confirm",
    "connect",
    "contact",
    "convert",
    "copy",
    "create",
    "customize",
    "delete",
    "deploy",
    "describe",
    "discover",
    "display",
    "download",
    "drag",
    "draw",
    "edit",
    "email",
    "enter",
    "explain",
    "explore",
    "export",
    "favorite",
    "fetch",
    "fill",
    "filter",
    "find",
    "follow",
    "generate",
    "get",
    "give",
    "go",
    "hear",
    "hide",
    "highlight",
    "import",
    "inform",
    "inspect",
    "install",
    "invite",
    "join",
    "keep",
    "know",
    "learn",
    "leave",
    "like",
    "link",
    "list",
    "listen",
    "load",
    "locate",
    "log",
    "login",
    "make",
    "manage",
    "map",
    "mark",
    "measure",
    "merge",
    "message",
    "monitor",
    "move",
    "navigate",
    "notify",
    "offer",
    "open",
    "order",
    "pay",
    "personalize",
    "phone",
    "pick",
    "pin",
    "place",
    "plan",
    "play",
    "plot",
    "post",
    "present",
    "preview",
    "print",
    "promote",
    "provide",
    "publish",
    "rate",
    "reach",
    "read",
    "receive",
    "record",
    "refresh",
    "register",
    "reject",
    "remove",
    "rename",
    "reorder",
    "reply",
    "report",
    "request",
    "reschedule",
    "reserve",
    "reset",
    "resize",
    "restore",
    "review",
    "rotate",
    "run",
    "save",
    "scan",
    "schedule",
    "scroll",
    "search",
    "see",
    "select",
    "send",
    "set",
    "share",
    "show",
    "sign",
    "simulate",
    "sort",
    "start",
    "stop",
    "stream",
    "submit",
    "subscribe",
    "switch",
    "sync",
    "tag",
    "take",
    "test",
    "track",
    "translate",
    "understand",
    "unsubscribe",
    "update",
    "upgrade",
    "upload",
    "use",
    "validate",
    "verify",
    "view",
    "visit",
    "visualize",
    "vote",
    "watch",
    "write",
    "zoom",
];

const NOT_VERBS: &[&str] = &[
    "a", "an", "the", "my", "your", "his", "her", "its", "our", "their", "this", "that", "these", "those", "some",
    "all", "every", "each",
];

/// Whether a line starts with what someone does: `views their profile`, not `the profile` or
/// `viewing`. The problem, in words, when it doesn't.
pub fn verb_problem(line: &str) -> Option<String> {
    let mut words = line.split_whitespace().map(|w| w.trim_matches(|c: char| !c.is_alphanumeric()).to_lowercase());
    let mut word = words.next()?;
    if ["can", "may", "will", "must", "should", "could", "to"].contains(&word.as_str()) {
        word = words.next()?;
    }
    if NOT_VERBS.contains(&word.as_str()) {
        return Some(format!("start with what the user does, a verb: \"views {line}\", not \"{line}\""));
    }
    if word.len() > 4 && word.ends_with("ing") {
        return Some(format!(
            "use the verb, not the -ing form: \"books a service\", not \"booking a service\" (\"{word}\")"
        ));
    }
    let known = |w: &str| VERBS.contains(&w);
    let forms = [
        word.clone(),
        word.strip_suffix("ies").map(|s| format!("{s}y")).unwrap_or_default(),
        word.strip_suffix("es").unwrap_or_default().to_string(),
        word.strip_suffix('s').unwrap_or_default().to_string(),
        word.strip_suffix("ied").map(|s| format!("{s}y")).unwrap_or_default(),
        word.strip_suffix("ed").unwrap_or_default().to_string(),
        word.strip_suffix('d').unwrap_or_default().to_string(),
    ];
    if forms.iter().any(|f| known(f)) || (word.len() > 3 && word.ends_with('s') && !word.ends_with("ss")) {
        return None;
    }
    Some(format!(
        "start with a verb, like \"views\", \"books\" or \"sends\". If \"{word}\" is one, write it as \"{word}s …\""
    ))
}

/// A text as it goes in a URL's query: `"google calendar"` → `"google%20calendar"`.
pub fn url_encode(text: &str) -> String {
    text.bytes()
        .map(|b| match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => (b as char).to_string(),
            _ => format!("%{b:02X}"),
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dates() {
        assert!(is_date("2027-02-28"));
        assert!(is_date("2028-02-29"));
        assert!(!is_date("2027-02-29"));
        assert!(!is_date("no"));
        assert!(!is_date("28.2.2027"));
        assert!(!is_date("2027-13-01"));
    }

    #[test]
    fn lines_start_with_a_verb() {
        assert_eq!(verb_problem("books a service time"), None);
        assert_eq!(verb_problem("see the opening hours"), None);
        assert_eq!(verb_problem("replies to a review"), None);
        assert_eq!(verb_problem("can call the shop"), None);
        assert_eq!(verb_problem("geocodes an address"), None);
        assert!(verb_problem("the profile").is_some());
        assert!(verb_problem("booking a service").is_some());
        assert!(verb_problem("profile page").is_some());
    }

    #[test]
    fn urls() {
        assert_eq!(url_encode("google calendar & PWA"), "google%20calendar%20%26%20PWA");
    }

    #[test]
    fn slugs() {
        assert_eq!(slug("Asset details"), "asset-details");
        assert_eq!(slug("  3D view / assets! "), "3d-view-assets");
        assert_eq!(slug("Twinora"), "twinora");
    }

    #[test]
    fn articles() {
        assert_eq!(article("engineer"), "an engineer");
        assert_eq!(article("site manager"), "a site manager");
        assert_eq!(article("an operator"), "an operator");
    }

    #[test]
    fn initials_and_titles() {
        assert_eq!(initials("Processing worker"), "PW");
        assert_eq!(initials("Engineer"), "E");
        assert_eq!(title("field-app"), "Field App");
    }
}
