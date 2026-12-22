//! The suggestions from the real catalog, for a real project: the car-service site from a first
//! walk-through of groundwork (Valkeakosken Autohuolto: a one-page site with booking and reviews).

use groundwork_adapters::catalog::LayeredCatalog;
use groundwork_adapters::yaml::Saphyr;
use groundwork_domain::suggest::{Ranked, rank, words};
use groundwork_services::catalog::load_catalog;
use serde_json::{Value, json};

fn answers() -> Value {
    json!({
        "scope": {"complexity": "landing", "kind": "frontend", "users": ["visitors"],
                  "publish": ["cloudflare"], "risks": ["outside-services"]},
        "idea": {
            "problem": "Customers can't easily find the shop's services and opening hours online, or book without calling.",
            "roles": [
                {"role": "Customer", "does": "sees the company's information, books a service, gets an email confirmation, reads testimonials, calls with one click, installs the PWA"},
                {"role": "Engineer", "does": "updates the site's data to be up to date with the services the owner provides"}
            ],
            "wont_do": ["no user accounts", "no admin panel", "one page only"],
            "scope_rule": "No new pages in the application: modals handle the user's interactions."
        }
    })
}

fn ranked(list: &str) -> Vec<Ranked> {
    let catalog = load_catalog(&LayeredCatalog::new(None), &Saphyr).unwrap();
    let root = answers();
    let text: String = ["scope", "idea"].iter().map(|k| words(&root[*k])).collect();
    rank(&catalog.suggestions[list], &text, &root)
}

fn names(r: &[Ranked], from: f64) -> Vec<&str> {
    r.iter().filter(|s| s.score >= from).map(|s| s.name.as_str()).collect()
}

#[test]
fn the_research_questions_fit_a_booking_site() {
    let r = ranked("unknowns");
    let likely = names(&r, 0.5);
    for wanted in ["booking calendar", "send email", "Google reviews", "installable", "Click-to-call"] {
        assert!(likely.iter().any(|n| n.contains(wanted)), "{wanted} not suggested: {likely:?}");
    }
    assert!(!names(&r, 0.0).iter().any(|n| n.contains("sign users in")), "no accounts, no sign-in");
}

#[test]
fn the_patterns_fit_a_one_page_frontend() {
    let r = ranked("patterns");
    let likely = names(&r, 0.5);
    for wanted in ["Static single-page site", "Progressive web app", "Modals for interactions"] {
        assert!(likely.contains(&wanted), "{wanted} not suggested: {likely:?}");
    }
    // A frontend gets no server patterns.
    assert!(!names(&r, 0.0).contains(&"Hexagonal architecture (ports and adapters)"));
}
