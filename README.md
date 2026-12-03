# LearnSwap

<img width="1497" height="747" alt="image" src="https://github.com/user-attachments/assets/4532d283-f2d7-475e-ac76-d13912b8a9b3" />


LearnSwap is a site where people trade skills.
You list what you can teach and what you want to learn, and LearnSwap pairs you
with someone only if you can each teach the other something.

The server is Rust, using Axum and Tokio. Pages are MiniJinja templates,
tower-http serves the images, and Tailwind loads from a CDN, so there's no
frontend build step.

## Features

- Create an account, then log in and out.
- Set up a profile with the skills you can teach and the ones you want to learn.
- Browse and search other members.
- Get matched with people where the trade goes both ways.
- Everything is saved in a SQLite database (`data/learnswap.db`).

## Run locally

Requires [Rust](https://rustup.rs) 1.85+.

```bash
cargo run
```

Then open <http://localhost:3000>. The port is hard-coded in `src/main.rs` for now.

| Route | Returns |
| --- | --- |
| `GET /` | Homepage (`templates/index.html`) |
| `GET /health` | Plain-text health check |
| `GET /signup` `POST /signup` | Create an account |
| `GET /login` `POST /login` | Log in |
| `POST /logout` | Log out |
| `GET /profile` `POST /profile` | View and edit your skills |
| `GET /members` | Browse and search members |
| `GET /matches` | See people you can trade with |
| `GET /static/images/*` | Files from `static/images/` |

Templates get compiled into the binary, so you have to restart the server to see
template changes.

## Project layout

```
src/main.rs        Template setup, routes, server start
src/models.rs      User type and skill parsing
src/db.rs          SQLite access (users, sessions, matches)
src/routes/        Request handlers (pages.rs, auth.rs, health.rs)
templates/         HTML templates
static/images/     Images
Dockerfile         Multi-stage build
.github/workflows/ CI: build + test, Docker publish to GHCR, CodeQL, dependency review
```

## Docker

```bash
docker build -t learnswap .
docker run -d -p 80:3000 -v learnswap-data:/app/data learnswap
```

## Docker Compose

```bash
docker compose up -d
```

## Kubernetes

```bash
kubectl apply -f kubernetes.yaml
```
