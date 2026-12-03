use super::{current_user, render, Ctx};
use crate::AppState;
use axum::{
    extract::State,
    http::HeaderMap,
    response::Html,
};

pub async fn home_handler(State(state): State<AppState>, headers: HeaderMap) -> Html<String> {
    let ctx = Ctx {
        user: current_user(&state, &headers),
        ..Default::default()
    };
    Html(render(&state, "index.html", ctx))
}

pub async fn signup_page(State(state): State<AppState>, headers: HeaderMap) -> Html<String> {
    let ctx = Ctx {
        user: current_user(&state, &headers),
        ..Default::default()
    };
    Html(render(&state, "signup.html", ctx))
}

pub async fn login_page(State(state): State<AppState>, headers: HeaderMap) -> Html<String> {
    let ctx = Ctx {
        user: current_user(&state, &headers),
        ..Default::default()
    };
    Html(render(&state, "login.html", ctx))
}

// helper used by auth handlers to render an error page
pub fn render_error_page(state: &AppState, template: &str, user: Option<crate::models::User>, error: &str, teach: &str, want: &str) -> Html<String> {
    let ctx = Ctx {
        user,
        error: Some(error.to_string()),
        teach: teach.to_string(),
        want: want.to_string(),
        ..Default::default()
    };
    Html(render(state, template, ctx))
}
