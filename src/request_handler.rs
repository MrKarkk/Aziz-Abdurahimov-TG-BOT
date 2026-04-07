use reqwest::Client;
use serde_json::Value;

pub async fn handle_request(url: &str, body: Value, header_value: &str) -> Result<Value, Box<dyn std::error::Error + Send + Sync>> {
    let client = Client::new();
    let response = client
        .post(url)
        .json(&body)
        .header("Authorization", header_value)
        .send()
        .await?;

    if !response.status().is_success() {
        let status = response.status();
        let error_text = response.text().await?;
        log::error!("Запрос не выполнен со статусом {}: {}", status, error_text);
        return Err(format!("Запрос не выполнен со статусом {}: {}", status, error_text).into());
    }
    log::info!("Запрос выполнен успешно со статусом {}", response.status());
    Ok(response.json().await?)
}