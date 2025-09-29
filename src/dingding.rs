use base64::Engine;
use base64::engine::general_purpose;
use chrono::Local;
use reqwest::Client;
use ring::hmac;
use std::error::Error;
use std::time::Instant;

fn hmac_sha256_with_ring(key: &[u8], data: &[u8]) -> Vec<u8> {
    let key = hmac::Key::new(hmac::HMAC_SHA256, key);
    let signature = hmac::sign(&key, data);
    signature.as_ref().to_vec()
}
pub async fn notify_dingding(
    client: &Client,
    access_token: &str,
    secret: Option<&str>,
    markdown: &str,
) -> Result<String, Box<dyn Error>> {
    let start = Instant::now();

    let url = if let Some(key) = secret {
        if key.is_empty() {
            return Err("dingding secret key is empty".into());
        }
        let timestamp = Local::now().timestamp_millis();
        let sign_data = format!("{}\n{}", timestamp, key);
        let base64_string = general_purpose::STANDARD
            .encode(hmac_sha256_with_ring(key.as_bytes(), sign_data.as_bytes()));

        format!(
            "https://oapi.dingtalk.com/robot/send?access_token={}&timestamp={}&sign={}",
            access_token,
            timestamp,
            urlencoding::encode(&base64_string)
        )
    } else {
        format!(
            "https://oapi.dingtalk.com/robot/send?access_token={}",
            access_token
        )
    };

    let response = client
        .post(&url)
        .header("Content-Type", "application/json")
        .json(&serde_json::json!({
            "msgtype":"markdown",
            "markdown": {
                "title": "空投通知",
                "text":markdown,
            },
        }))
        .send()
        .await?;
    let code = response.status();
    let text = response.text().await?;
    log::info!(
        "[dingding]请求状态码 {} 请求耗时 {:?} 请求结果 {}",
        code,
        start.elapsed(),
        text
    );
    Ok(text)
}
