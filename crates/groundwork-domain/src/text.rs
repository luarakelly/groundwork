//! Small text rules the documents share: slugs and articles.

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

#[cfg(test)]
mod tests {
    use super::*;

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
