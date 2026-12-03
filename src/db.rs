use crate::models::{parse_skills, User};
use rusqlite::{Connection, Result as SqlResult};
use std::sync::Mutex;

// the tables we need
const SCHEMA: &str = "
CREATE TABLE IF NOT EXISTS users (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    username TEXT UNIQUE NOT NULL,
    password_hash TEXT NOT NULL,
    teach TEXT NOT NULL DEFAULT '',
    want TEXT NOT NULL DEFAULT '',
    created_at TEXT NOT NULL DEFAULT (datetime('now'))
);
CREATE TABLE IF NOT EXISTS sessions (
    token TEXT PRIMARY KEY,
    user_id INTEGER NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    created_at TEXT NOT NULL DEFAULT (datetime('now'))
);
";

// the sqlite wrapper
pub struct Db {
    conn: Mutex<Connection>,
}

impl Db {
    // open the db file and make sure the tables exist
    pub fn open(path: &str) -> SqlResult<Self> {
        let conn = Connection::open(path)?;
        conn.execute_batch(SCHEMA)?;
        Ok(Self {
            conn: Mutex::new(conn),
        })
    }

    // convert db row into a User
    fn row_to_user(row: &rusqlite::Row) -> SqlResult<User> {
        let teach: String = row.get(3)?;
        let want: String = row.get(4)?;
        Ok(User {
            id: row.get(0)?,
            username: row.get(1)?,
            password_hash: row.get(2)?,
            teach: parse_skills(&teach),
            want: parse_skills(&want),
        })
    }

    // adds a new user to the db
    pub fn create_user(&self, username: &str, password_hash: &str) -> SqlResult<i64> {
        let conn = self.conn.lock().unwrap();
        conn.execute(
            "INSERT INTO users (username, password_hash) VALUES (?1, ?2)",
            [username, password_hash],
        )?;
        Ok(conn.last_insert_rowid())
    }

    // get user by name
    pub fn find_user_by_username(&self, username: &str) -> SqlResult<Option<User>> {
        let conn = self.conn.lock().unwrap();
        let mut stmt = conn.prepare("SELECT id, username, password_hash, teach, want FROM users WHERE username = ?1")?;
        let mut rows = stmt.query([username])?;
        match rows.next()? {
            Some(row) => Ok(Some(Self::row_to_user(row)?)),
            None => Ok(None),
        }
    }

    // looks up a user by their id
    pub fn find_user_by_id(&self, id: i64) -> SqlResult<Option<User>> {
        let conn = self.conn.lock().unwrap();
        let mut stmt = conn.prepare("SELECT id, username, password_hash, teach, want FROM users WHERE id = ?1")?;
        let mut rows = stmt.query([id])?;
        match rows.next()? {
            Some(row) => Ok(Some(Self::row_to_user(row)?)),
            None => Ok(None),
        }
    }

    // save the new skills
    pub fn update_profile(&self, id: i64, teach: &str, want: &str) -> SqlResult<()> {
        let conn = self.conn.lock().unwrap();
        conn.execute(
            "UPDATE users SET teach = ?1, want = ?2 WHERE id = ?3",
            [teach, want, &id.to_string()],
        )?;
        Ok(())
    }

    // gets all users, optionally filtered by search
    pub fn list_members(&self, query: &str) -> SqlResult<Vec<User>> {
        let conn = self.conn.lock().unwrap();
        let mut stmt = conn.prepare("SELECT id, username, password_hash, teach, want FROM users")?;
        let rows = stmt.query_map([], Self::row_to_user)?;
        let mut members = Vec::new();
        for row in rows {
            let user = row?;
            if query.is_empty() {
                members.push(user);
                continue;
            }
            let q = query.to_lowercase();
            let in_name = user.username.to_lowercase().contains(&q);
            let in_skills = user.teach.iter().chain(user.want.iter()).any(|s| s.to_lowercase().contains(&q));
            if in_name || in_skills {
                members.push(user);
            }
        }
        Ok(members)
    }

    // make session for a user
    pub fn create_session(&self, user_id: i64) -> SqlResult<String> {
        let token = uuid::Uuid::new_v4().to_string();
        let conn = self.conn.lock().unwrap();
        conn.execute(
            "INSERT INTO sessions (token, user_id) VALUES (?1, ?2)",
            [&token, &user_id.to_string()],
        )?;
        Ok(token)
    }

    // get the user from the session token
    pub fn user_by_session(&self, token: &str) -> SqlResult<Option<User>> {
        let conn = self.conn.lock().unwrap();
        let mut stmt = conn.prepare(
            "SELECT u.id, u.username, u.password_hash, u.teach, u.want FROM users u JOIN sessions s ON s.user_id = u.id WHERE s.token = ?1"
        )?;
        let mut rows = stmt.query([token])?;
        match rows.next()? {
            Some(row) => Ok(Some(Self::row_to_user(row)?)),
            None => Ok(None),
        }
    }

    // removes a session
    pub fn delete_session(&self, token: &str) -> SqlResult<()> {
        let conn = self.conn.lock().unwrap();
        conn.execute("DELETE FROM sessions WHERE token = ?1", [token])?;
        Ok(())
    }

    // people you could trade with: you teach something they want AND they teach something you want
    // both ways trade check
    pub fn find_matches(&self, user: &User) -> SqlResult<Vec<User>> {
        let all = self.list_members("")?;
        let mut matches = Vec::new();
        for other in all {
            if other.id == user.id {
                continue;
            }
            let they_want_what_you_teach = other.want.iter().any(|s| {
                user.teach.iter().any(|t| t.to_lowercase() == s.to_lowercase())
            });
            let you_want_what_they_teach = user.want.iter().any(|w| {
                other.teach.iter().any(|t| t.to_lowercase() == w.to_lowercase())
            });
            if they_want_what_you_teach && you_want_what_they_teach {
                matches.push(other);
            }
        }
        Ok(matches)
    }

    // counts users
    pub fn count_users(&self) -> SqlResult<i64> {
        let conn = self.conn.lock().unwrap();
        conn.query_row("SELECT COUNT(*) FROM users", [], |row| row.get(0))
    }
}

// test stuff
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_create_and_find_user() {
        let db = Db::open(":memory:").unwrap();
        db.create_user("ada", "hash123").unwrap();
        let user = db.find_user_by_username("ada").unwrap().unwrap();
        assert_eq!(user.username, "ada");
    }

    #[test]
    fn test_find_matches() {
        let db = Db::open(":memory:").unwrap();
        let a = db.create_user("ada", "hash").unwrap();
        let b = db.create_user("bob", "hash").unwrap();
        db.update_profile(a, "python, math", "guitar").unwrap();
        db.update_profile(b, "guitar", "python").unwrap();
        let ada = db.find_user_by_id(a).unwrap().unwrap();
        let matches = db.find_matches(&ada).unwrap();
        assert_eq!(matches.len(), 1);
        assert_eq!(matches[0].username, "bob");
    }
}
