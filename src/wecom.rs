use reqwest::Client;
use std::error::Error;
use std::time::Instant;

/// 发送企业微信机器人通知
///
/// # Arguments
///
/// * `client`:
/// * `key`:
/// * `markdown`:
///
/// returns: Result<String, Box<dyn Error, Global>>
///
/// # Examples
///
/// ```
///
/// ```
pub async fn notify_wecom(
    client: &Client,
    key: &str,
    markdown: &str,
) -> Result<String, Box<dyn Error>> {
    if key.is_empty() {
        return Err("key is empty".into());
    }
    let start = Instant::now();
    let response = client
        .post(&format!(
            "https://qyapi.weixin.qq.com/cgi-bin/webhook/send?key={}",
            key
        ))
        .header("Content-Type", "application/json")
        .json(&serde_json::json!({
            "msgtype":"markdown",
            "markdown": {
                "content":markdown,
            },
        }))
        .send()
        .await?;
    let code = response.status();
    let text = response.text().await?;
    log::info!(
        "[wecom]请求状态码 {} 请求耗时 {:?} 请求结果 {}",
        code,
        start.elapsed(),
        text
    );
    Ok(text)
}
