use serde::Serialize;

#[derive(Debug, Clone, Serialize)]
pub struct User {
    pub id: i64,
    pub username: String,
    pub password_hash: String,
    pub teach: Vec<String>,
    pub want: Vec<String>,
}

// split a comma separated skills string into a list of cleaned up skills
pub fn parse_skills(raw: &str) -> Vec<String> {
    raw.split(',')
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .collect()
}

pub fn skills_to_string(skills: &[String]) -> String {
    skills.join(", ")
}
