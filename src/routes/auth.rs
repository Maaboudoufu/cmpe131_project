use super::current_user;
use crate::{AppState, routes::pages::render_error_page};
use axum::{
    extract::State,
    http::{HeaderMap, HeaderValue},
    response::{IntoResponse, Redirect},
    Form,
};
use serde::Deserialize;

#[derive(Deserialize)]
// the form data
pub struct Credentials {
    username: String,
    password: String,
}

// make session cookie
fn session_cookie(token: &str) -> HeaderValue {
    HeaderValue::from_str(&format!("session={}; HttpOnly; SameSite=Lax; Path=/", token)).unwrap()
}

// clears the cookie on logout
fn clear_cookie() -> HeaderValue {
    HeaderValue::from_str("session=; HttpOnly; SameSite=Lax; Path=/; Max-Age=0").unwrap()
}

// sign up a new user
pub async fn signup_post(
    State(state): State<AppState>,
    headers: HeaderMap,
    Form(form): Form<Credentials>,
) -> axum::response::Response {
    let username = form.username.trim().to_string();
    // check the username
    if username.len() < 2 {
        return render_error_page(&state, "signup.html", current_user(&state, &headers), "username needs at least 2 characters", "", "").into_response();
    }
    // check the password
    if form.password.len() < 4 {
        return render_error_page(&state, "signup.html", current_user(&state, &headers), "password needs at least 4 characters", "", "").into_response();
    }
    // check username is free
    if state.db.find_user_by_username(&username).unwrap_or(None).is_some() {
        return render_error_page(&state, "signup.html", current_user(&state, &headers), "that username is taken", "", "").into_response();
    }
    // hash the password
    let hash = bcrypt::hash(&form.password, bcrypt::DEFAULT_COST).unwrap();
    let user_id = match state.db.create_user(&username, &hash) {
        Ok(id) => id,
        Err(_) => {
            return render_error_page(&state, "signup.html", current_user(&state, &headers), "something went wrong, try again", "", "").into_response()
        }
    };
    let token = state.db.create_session(user_id).unwrap();
    let mut response = Redirect::to("/profile").into_response();
    response.headers_mut().insert("set-cookie", session_cookie(&token));
    response
}

// login a user
pub async fn login_post(
    State(state): State<AppState>,
    headers: HeaderMap,
    Form(form): Form<Credentials>,
) -> axum::response::Response {
    let username = form.username.trim().to_string();
    // get user
    let user = state.db.find_user_by_username(&username).unwrap_or(None);
    let Some(user) = user else {
        return render_error_page(&state, "login.html", current_user(&state, &headers), "wrong username or password", "", "").into_response();
    };
    // check the password
    let ok = bcrypt::verify(&form.password, &user.password_hash).unwrap_or(false);
    if !ok {
        return render_error_page(&state, "login.html", current_user(&state, &headers), "wrong username or password", "", "").into_response();
    }
    let token = state.db.create_session(user.id).unwrap();
    let mut response = Redirect::to("/profile").into_response();
    response.headers_mut().insert("set-cookie", session_cookie(&token));
    response
}

// logout
pub async fn logout(State(state): State<AppState>, headers: HeaderMap) -> axum::response::Response {
    // read the cookie manually here because we don't have a session middleware yet
    if let Some(cookie) = headers.get("cookie").and_then(|c| c.to_str().ok()) {
        for part in cookie.split(';') {
            if let Some((name, value)) = part.trim().split_once('=') {
                if name == "session" {
                    let _ = state.db.delete_session(value);
                }
            }
        }
    }
    let mut response = Redirect::to("/").into_response();
    response.headers_mut().insert("set-cookie", clear_cookie());
    response
}
