mod db;
mod models;
mod routes;

use axum::{
    Router,
    routing::{get, post},
};
use minijinja::Environment;
use std::sync::Arc;
use tower_http::services::ServeDir;

// state shared with handlers
#[derive(Clone)]
pub struct AppState {
    pub env: Arc<Environment<'static>>,
    pub db: Arc<db::Db>,
}

// start the server
#[tokio::main]
async fn main() {
    // template setup
    let mut env = Environment::new();
    // compile the templates into the binary
    for (name, src) in [
        ("index.html", include_str!("../templates/index.html")),
        ("base.html", include_str!("../templates/base.html")),
        ("signup.html", include_str!("../templates/signup.html")),
        ("login.html", include_str!("../templates/login.html")),
        ("profile.html", include_str!("../templates/profile.html")),
        ("members.html", include_str!("../templates/members.html")),
        ("matches.html", include_str!("../templates/matches.html")),
    ] {
        env.add_template(name, src).unwrap();
    }

    // keep the sqlite db in a folder that docker can mount a volume on
    std::fs::create_dir_all("data").unwrap(); // make sure folder exists

    let state = AppState {
        env: Arc::new(env),
        db: Arc::new(db::Db::open("data/learnswap.db").unwrap()),
    };

    // the routes
    let app = Router::new()
        .route("/", get(routes::pages::home_handler))
        .route("/health", get(routes::health::health))
        .route("/signup", get(routes::pages::signup_page).post(routes::auth::signup_post))
        .route("/login", get(routes::pages::login_page).post(routes::auth::login_post))
        .route("/logout", post(routes::auth::logout))
        .route("/profile", get(routes::pages::profile_page).post(routes::pages::profile_post))
        .route("/members", get(routes::pages::members_page))
        .route("/matches", get(routes::pages::matches_page))
        .nest_service("/static/images", ServeDir::new("./static/images"))
        .with_state(state);

    // port is hard coded for now
    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000").await.unwrap();

    // go
    axum::serve(listener, app).await.unwrap();
}
