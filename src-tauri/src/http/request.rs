use crate::logger;
use crate::oauth::auth::extract_access_refresh_token_from_response;
use crate::oauth::token::get_token;
use reqwest::{Client, RequestBuilder, Response};

async fn send_with_retry<F>(
    client: &Client,
    method: &str,
    url: &str,
    build: F,
) -> Result<Response, String>
where
    F: Fn(&Client, &str, &str) -> RequestBuilder,
{
    let mut retry_count = 0;
    let max_retries = 1;

    loop {
        let token = get_token().await.map_err(|e| {
            let msg = format!("No access token found: {}", e);
            eprintln!("{}", msg);
            logger::error(&format!("{} {} - {}", method, url, msg));
            msg
        })?;

        if retry_count == 0 {
            logger::log(&format!("{} {} - sending request", method, url));
        } else {
            logger::log(&format!(
                "{} {} - retrying request ({}/{})",
                method, url, retry_count, max_retries
            ));
        }

        let response = build(client, url, &token).send().await.map_err(|e| {
            logger::error(&format!("{} {} - request error: {}", method, url, e));
            e.to_string()
        })?;

        let status = response.status();

        if status.is_success() {
            logger::log(&format!("{} {} - {}", method, url, status));
            return Ok(response);
        }

        if status == reqwest::StatusCode::UNAUTHORIZED {
            if retry_count >= max_retries {
                let msg = "Max retries reached: Still unauthorized after token refresh.";
                logger::error(&format!("{} {} - {} ({})", method, url, status, msg));
                return Err(msg.into());
            }

            eprintln!("Unauthorized access - attempting to refresh token...");
            logger::warning(&format!(
                "{} {} - {} (refreshing token, retry {}/{})",
                method,
                url,
                status,
                retry_count + 1,
                max_retries
            ));

            if let Err(e) = extract_access_refresh_token_from_response(client).await {
                logger::error(&format!("{} {} - token refresh failed: {}", method, url, e));
                return Err(e);
            }

            retry_count += 1;
            continue;
        }

        let text = response
            .text()
            .await
            .unwrap_or_else(|_| "Failed to read error response".to_string());
        let msg = format!("Request failed with status {}: {}", status, text);
        eprintln!("{}", msg);
        logger::error(&format!("{} {} - {}", method, url, msg));
        return Err(msg);
    }
}

pub async fn get_request(client: &Client, url: &str) -> Result<String, String> {
    let response = send_with_retry(client, "GET", url, |c, u, token| {
        c.get(u).bearer_auth(token)
    })
    .await?;

    response.text().await.map_err(|e| {
        let msg = format!("Failed to read response text: {}", e);
        logger::error(&format!("GET {} - {}", url, msg));
        msg
    })
}

pub async fn post_request<P, R>(client: &Client, url: &str, params: &P) -> Result<R, String>
where
    P: serde::Serialize,
    R: serde::de::DeserializeOwned,
{
    let response = send_with_retry(client, "POST", url, |c, u, token| {
        c.post(u).bearer_auth(token).json(params)
    })
    .await?;

    response.json::<R>().await.map_err(|e| {
        let msg = format!("Failed to parse JSON: {}", e);
        logger::error(&format!("POST {} - {}", url, msg));
        msg
    })
}

pub async fn put_request<P, R>(client: &Client, url: &str, params: &P) -> Result<R, String>
where
    P: serde::Serialize,
    R: serde::de::DeserializeOwned,
{
    let response = send_with_retry(client, "PUT", url, |c, u, token| {
        c.put(u).bearer_auth(token).json(params)
    })
    .await?;

    response.json::<R>().await.map_err(|e| {
        let msg = format!("Failed to parse JSON: {}", e);
        logger::error(&format!("PUT {} - {}", url, msg));
        msg
    })
}
