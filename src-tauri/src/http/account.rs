use crate::config::env::{
    load_base_uri,
    load_client_id,
    load_redirect_uri,
    load_secret_key
};
use crate::logger;
use reqwest::Client;
use std::collections::HashMap;
use std::time::Duration;

pub async fn send_request_access_token(client: &Client, code: &str) -> Result<String, String> {
    println!(
        "Sending request to exchange code for access token with code: {}",
        code
    );
    let client_id = load_client_id();
    let redirect_uri = load_redirect_uri();
    let secret_key = load_secret_key();
    let base_uri = load_base_uri();
    let url = format!("{}oauth/token", base_uri);

    let mut params = HashMap::new();
    params.insert("code", code);
    params.insert("client_id", &client_id);
    params.insert("client_secret", &secret_key);
    params.insert("redirect_uri", &redirect_uri);
    params.insert("grant_type", "authorization_code");

    logger::log(&format!(
        "POST {} (grant_type=authorization_code) - sending request",
        url
    ));

    let response = client
        .post(&url)
        .timeout(Duration::from_secs(5))
        .form(&params)
        .send()
        .await;

    match response {
        Ok(resp) => {
            let status = resp.status();
            let text = resp.text().await.map_err(|e| {
                logger::error(&format!(
                    "POST {} (grant_type=authorization_code) - failed to read response text: {}",
                    url, e
                ));
                e.to_string()
            })?;
            if status.is_success() {
                logger::log(&format!(
                    "POST {} (grant_type=authorization_code) - {}",
                    url, status
                ));
            } else {
                logger::error(&format!(
                    "POST {} (grant_type=authorization_code) - {}",
                    url, status
                ));
            }
            Ok(text)
        },
        Err(e) => {
            eprintln!("Failed to send token request: {}", e);
            logger::error(&format!(
                "POST {} (grant_type=authorization_code) - request error: {}",
                url, e
            ));
            return Err(format!("Failed to send token request: {}", e));
        }
    }
}


pub async fn get_user_detail(access_token: &str) -> Result<serde_json::Value, String> {
    let base_uri = load_base_uri();
    let url = format!("{}api/user", base_uri);

    logger::log(&format!("GET {} - sending request", url));

    let client = reqwest::Client::new();
    let response = client
        .get(&url)
        .timeout(Duration::from_secs(5))
        .bearer_auth(access_token)
        .send()
        .await
        .map_err(|e| {
            logger::error(&format!("GET {} - request error: {}", url, e));
            e.to_string()
        })?;

    let status = response.status();
    if status.is_success() {
        let user_info = response.json::<serde_json::Value>().await.map_err(|e| {
            logger::error(&format!("GET {} - failed to parse JSON: {}", url, e));
            e.to_string()
        })?;
        logger::log(&format!("GET {} - {}", url, status));
        Ok(user_info)
    } else {
        if status == reqwest::StatusCode::UNAUTHORIZED {
            logger::warning(&format!("GET {} - {}", url, status));
        } else {
            logger::error(&format!("GET {} - {}", url, status));
        }
        Err(format!(
            "Failed to fetch user details: HTTP {}",
            status
        ))
    }
}


pub async fn send_request_with_refresh_token(client: &Client, refresh_token: &str) -> Result<String, String> {
    println!(
        "Sending request to exchange refresh token for access token with refresh token: {}",
        refresh_token
    );
    let client_id = load_client_id();
    let redirect_uri = load_redirect_uri();
    let secret_key = load_secret_key();
    let base_uri = load_base_uri();
    let url = format!("{}oauth/token", base_uri);

    let mut params = HashMap::new();
    params.insert("refresh_token", refresh_token);
    params.insert("client_id", &client_id);
    params.insert("client_secret", &secret_key);
    params.insert("redirect_uri", &redirect_uri);
    params.insert("grant_type", "refresh_token");

    logger::log(&format!(
        "POST {} (grant_type=refresh_token) - sending request",
        url
    ));

    let response = client
        .post(&url)
        .timeout(Duration::from_secs(5))
        .form(&params)
        .send()
        .await;

    match response {
        Ok(resp) => {
            let status = resp.status();
            let text = resp.text().await.map_err(|e| {
                logger::error(&format!(
                    "POST {} (grant_type=refresh_token) - failed to read response text: {}",
                    url, e
                ));
                e.to_string()
            })?;
            if status.is_success() {
                logger::log(&format!(
                    "POST {} (grant_type=refresh_token) - {}",
                    url, status
                ));
            } else {
                logger::error(&format!(
                    "POST {} (grant_type=refresh_token) - {}",
                    url, status
                ));
            }
            Ok(text)
        },
        Err(e) => {
            eprintln!("Failed to send token request: {}", e);
            logger::error(&format!(
                "POST {} (grant_type=refresh_token) - request error: {}",
                url, e
            ));
            return Err(format!("Failed to send token request: {}", e));
        }
    }
}