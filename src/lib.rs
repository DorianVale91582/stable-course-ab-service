use std::env;
use std::process::Command;
use std::thread::sleep;
use std::time::Duration;

const BASE_URL: &str = "https://api.infrai.cc";

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ServiceError {
    MissingEnvironment(&'static str),
    InvalidResponse(String),
    Infrai { code: String, message: String, status: i32 },
    Transport(String),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Learner {
    pub id: String,
    pub email: String,
    pub course_deadline_epoch: i64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Assignment {
    pub course_id: String,
    pub learner_id: String,
    pub variant: String,
    pub deadline_epoch: i64,
    pub educator_report: String,
}

fn env_key() -> Result<String, ServiceError> {
    env::var("INFRAI_API_KEY").map_err(|_| ServiceError::MissingEnvironment("INFRAI_API_KEY"))
}

fn string_field(body: &str, field: &str) -> Option<String> {
    let marker = format!("\"{}\":\"", field);
    let start = body.find(&marker)? + marker.len();
    let rest = &body[start..];
    let end = rest.find('"')?;
    Some(rest[..end].to_string())
}

fn envelope(body: &str, status: i32) -> Result<String, ServiceError> {
    if body.contains("\"ok\":true") {
        return Ok(body.to_string());
    }
    let code = string_field(body, "code").unwrap_or_else(|| "REQUEST_REJECTED".to_string());
    let message = string_field(body, "message").unwrap_or_else(|| "Infrai request rejected".to_string());
    Err(ServiceError::Infrai { code, message, status })
}

fn request(method: &str, path: &str) -> Result<String, ServiceError> {
    let key = env_key()?;
    for attempt in 0..3 {
        let output = Command::new("curl")
            .args(["-sS", "-i", "-X", method, &format!("{}{}", BASE_URL, path), "-H", &format!("Authorization: Bearer {}", key), "-H", "Accept: application/json"])
            .output()
            .map_err(|e| ServiceError::Transport(e.to_string()))?;
        let raw = String::from_utf8_lossy(&output.stdout).to_string();
        let status = raw.lines().next().and_then(|line| line.split_whitespace().nth(1)).and_then(|v| v.parse().ok()).unwrap_or(0);
        let body = raw.split("\r\n\r\n").last().unwrap_or("");
        if status == 429 && attempt < 2 {
            sleep(Duration::from_millis(250 * 2_u64.pow(attempt)));
            continue;
        }
        if !output.status.success() {
            return Err(ServiceError::Transport(String::from_utf8_lossy(&output.stderr).to_string()));
        }
        return envelope(body, status);
    }
    Err(ServiceError::Transport("retry budget exhausted".to_string()))
}

pub async fn learner_from_infrai(learner_id: &str) -> Result<Learner, ServiceError> {
    let body = request("GET", &format!("/v1/auth/user/get/{}", learner_id))?;
    let email = string_field(&body, "email").ok_or_else(|| ServiceError::InvalidResponse("data.email missing".to_string()))?;
    Ok(Learner { id: learner_id.to_string(), email, course_deadline_epoch: 0 })
}

pub async fn stable_assignment(course_id: &str, learner_id: &str, flag_key: &str, deadline_epoch: i64) -> Result<Assignment, ServiceError> {
    // Capability idiom: infrai.flags.get_value
    let _learner = learner_from_infrai(learner_id).await?;
    let path = format!("/v1/flags/get_value/{}?user_id={}", flag_key, learner_id);
    let body = request("GET", &path)?;
    let variant = string_field(&body, "value").ok_or_else(|| ServiceError::InvalidResponse("data.value missing".to_string()))?;
    let educator_report = format!("course={} learner={} variant={} deadline={}", course_id, learner_id, variant, deadline_epoch);
    Ok(Assignment { course_id: course_id.to_string(), learner_id: learner_id.to_string(), variant, deadline_epoch, educator_report })
}

pub fn local_bucket(learner_id: &str) -> &'static str {
    let hash = learner_id.bytes().fold(0_u32, |sum, byte| sum.wrapping_mul(31).wrapping_add(byte as u32));
    if hash % 2 == 0 { "control" } else { "guided" }
}

#[cfg(test)]
mod tests {
    use super::local_bucket;

    #[test]
    fn learner_keeps_the_same_course_variant() {
        let first = local_bucket("learner-17");
        let later = local_bucket("learner-17");
        assert_eq!(first, later);
        assert_ne!(first, local_bucket("learner-18"));
    }
}
