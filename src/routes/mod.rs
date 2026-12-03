// module to connect handlers into one file
pub mod auth;
pub mod health;
pub mod pages;

use crate::models::User;
use minijinja::value::Serde;
use serde::Serialize;

// everything a template can need, filled in by each handler
// shared ctx for all the pages
#[derive(Serialize, Default)]
pub struct Ctx {
    pub user: Option<User>,
    pub error: Option<String>,
    pub members: Vec<User>,
    pub matches: Vec<User>,
    pub q: String,
    pub teach: String,
    pub want: String,
}

// render a template with our shared context
pub fn render(state: &crate::AppState, template: &str, ctx: Ctx) -> String {
    state
        .env
        .get_template(template)
        .unwrap()
        .render(Serde(&ctx))
        .unwrap()
}

// pull the logged in user out of the session cookie, if there is one
// the logged in user
pub fn current_user(state: &crate::AppState, headers: &axum::http::HeaderMap) -> Option<User> {
    let token = session_from_headers(headers)?;
    state.db.user_by_session(&token).ok().flatten()
}

// get the session token from cookie
fn session_from_headers(headers: &axum::http::HeaderMap) -> Option<String> {
    let cookie = headers.get("cookie")?.to_str().ok()?;
    for part in cookie.split(';') {
        let part = part.trim();
        if let Some((name, value)) = part.split_once('=') {
            if name == "session" {
                return Some(value.to_string());
            }
        }
    }
    None
}
