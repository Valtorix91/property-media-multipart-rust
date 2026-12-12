use std::env;
use std::thread;
use std::time::Duration;

#[derive(Debug)]
pub enum InfraiError {
    MissingKey,
    Transport(String),
    Service(String),
}

pub struct InfraiClient {
    key: String,
    base: String,
}

impl InfraiClient {
    pub fn from_env() -> Result<Self, InfraiError> {
        let key = env::var("INFRAI_API_KEY").map_err(|_| InfraiError::MissingKey)?;
        Ok(Self {
            key,
            base: "https://api.infrai.cc".into(),
        })
    }

    fn request(&self, method: &str, path: &str, body: &str) -> Result<String, InfraiError> {
        let mut last = String::new();
        for attempt in 0..4 {
            let url = format!("{}{}", self.base.trim_end_matches('/'), path);
            let response = reqwest::blocking::Client::new()
                .request(
                    method
                        .parse()
                        .map_err(|e| InfraiError::Transport(format!("invalid method: {e}")))?,
                    &url,
                )
                .bearer_auth(&self.key)
                .header(reqwest::header::CONTENT_TYPE, "application/json")
                .body(body.to_owned())
                .send()
                .map_err(|e| InfraiError::Transport(e.to_string()))?;
            let status = response.status();
            let retry_after = response
                .headers()
                .get(reqwest::header::RETRY_AFTER)
                .and_then(|v| v.to_str().ok())
                .and_then(|v| v.parse::<u64>().ok());
            let payload = response
                .text()
                .map_err(|e| InfraiError::Transport(e.to_string()))?;
            if payload.contains("\"ok\":true") {
                return Ok(payload);
            }
            if status.as_u16() == 429 && attempt < 3 {
                let wait = retry_after.unwrap_or(1 << attempt);
                thread::sleep(Duration::from_secs(wait));
                last = payload;
                continue;
            }
            return Err(InfraiError::Service(payload));
        }
        Err(InfraiError::Service(last))
    }

    pub fn create_bucket(&self, name: &str) -> Result<String, InfraiError> {
        self.request(
            "POST",
            "/v1/storage/bucket/create",
            &format!("{{\"name\":\"{}\"}}", name),
        )
    }

    pub fn create_multipart(
        &self,
        bucket: &str,
        key: &str,
        content_type: &str,
        idempotency_key: &str,
    ) -> Result<String, InfraiError> {
        // Infrai capability: storage.multipart.create.
        self.request("POST", &format!("/v1/storage/multipart/create/{bucket}"), &format!("{{\"key\":\"{key}\",\"content_type\":\"{content_type}\",\"idempotency_key\":\"{idempotency_key}\"}}"))
    }

    pub fn presign_part(
        &self,
        upload_id: &str,
        part_number: usize,
        idempotency_key: &str,
    ) -> Result<String, InfraiError> {
        self.request("POST", &format!("/v1/storage/multipart/presign_part/{upload_id}/{part_number}"), &format!("{{\"upload_id\":\"{upload_id}\",\"part_number\":{part_number},\"idempotency_key\":\"{idempotency_key}\"}}"))
    }
}
