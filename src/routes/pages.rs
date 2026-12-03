use super::{current_user, render, Ctx};
use crate::{AppState, models::skills_to_string};
use axum::{
    extract::{Query, State},
    http::HeaderMap,
    response::{Html, Redirect},
    Form,
};
use serde::Deserialize;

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

pub async fn profile_page(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<Html<String>, Redirect> {
    let Some(user) = current_user(&state, &headers) else {
        return Err(Redirect::to("/login"));
    };
    let ctx = Ctx {
        user: Some(user.clone()),
        teach: skills_to_string(&user.teach),
        want: skills_to_string(&user.want),
        ..Default::default()
    };
    Ok(Html(render(&state, "profile.html", ctx)))
}

#[derive(Deserialize)]
pub struct ProfileForm {
    teach: String,
    want: String,
}

pub async fn profile_post(
    State(state): State<AppState>,
    headers: HeaderMap,
    Form(form): Form<ProfileForm>,
) -> Result<Redirect, Html<String>> {
    let Some(user) = current_user(&state, &headers) else {
        return Err(Html("<p>You need to log in first. <a href='/login'>Log in</a></p>".to_string()));
    };
    let teach = form.teach.trim().to_string();
    let want = form.want.trim().to_string();
    if let Err(e) = state.db.update_profile(user.id, &teach, &want) {
        let ctx = Ctx {
            user: Some(user),
            error: Some(format!("could not save profile: {}", e)),
            teach: teach.clone(),
            want: want.clone(),
            ..Default::default()
        };
        return Err(Html(render(&state, "profile.html", ctx)));
    }
    Ok(Redirect::to("/profile"))
}

#[derive(Deserialize, Default)]
pub struct SearchParams {
    q: Option<String>,
}

pub async fn members_page(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(params): Query<SearchParams>,
) -> Html<String> {
    let q = params.q.unwrap_or_default();
    let user = current_user(&state, &headers);
    let mut members = state.db.list_members(&q).unwrap_or_default();
    members.retain(|m| Some(m.id) != user.as_ref().map(|u| u.id));
    let ctx = Ctx {
        user,
        members,
        q: q.clone(),
        ..Default::default()
    };
    Html(render(&state, "members.html", ctx))
}

pub async fn matches_page(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<Html<String>, Redirect> {
    let Some(user) = current_user(&state, &headers) else {
        return Err(Redirect::to("/login"));
    };
    let matches = state.db.find_matches(&user).unwrap_or_default();
    let ctx = Ctx {
        user: Some(user),
        matches,
        ..Default::default()
    };
    Ok(Html(render(&state, "matches.html", ctx)))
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
