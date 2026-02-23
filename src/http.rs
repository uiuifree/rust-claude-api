use crate::error::*;
use crate::AnthropicClient;
use serde_json::Value;
use std::time::Duration;

const RETRYABLE_STATUS_CODES: [u16; 3] = [429, 529, 500];

impl AnthropicClient {
    pub(crate) fn build_url(&self, path: &str) -> String {
        format!("{}{}", self.base_url, path)
    }

    pub(crate) fn build_request(
        &self,
        method: reqwest::Method,
        url: &str,
    ) -> reqwest::RequestBuilder {
        let mut builder = self
            .http_client
            .request(method, url)
            .header("x-api-key", &self.api_key)
            .header("anthropic-version", &self.anthropic_version)
            .header("content-type", "application/json");

        if !self.beta_features.is_empty() {
            builder = builder.header("anthropic-beta", self.beta_features.join(","));
        }

        builder
    }

    pub(crate) async fn send_request<R>(
        &self,
        method: reqwest::Method,
        path: &str,
        body: Option<&Value>,
    ) -> Result<R, AnthropicError>
    where
        R: for<'de> serde::Deserialize<'de>,
    {
        let url = self.build_url(path);
        let mut last_error: Option<AnthropicError> = None;

        for attempt in 0..=self.max_retries {
            if attempt > 0 {
                if let Some(ref err) = last_error {
                    if !err.is_retryable() {
                        return Err(err.clone());
                    }
                }
                let delay = self.calculate_retry_delay(attempt);
                tokio::time::sleep(delay).await;
            }

            let mut request = self.build_request(method.clone(), &url);
            if let Some(body) = body {
                request = request.json(body);
            }

            match request.send().await {
                Ok(response) => {
                    let status = response.status().as_u16();
                    let retry_after = response
                        .headers()
                        .get("retry-after")
                        .and_then(|v| v.to_str().ok())
                        .and_then(|v| v.parse::<u64>().ok());

                    let body_bytes = match response.bytes().await {
                        Ok(b) => b,
                        Err(e) => {
                            last_error = Some(AnthropicHttpError::new(status, e.to_string()).into());
                            continue;
                        }
                    };

                    let body_str = match String::from_utf8(body_bytes.to_vec()) {
                        Ok(s) => s,
                        Err(e) => {
                            last_error = Some(AnthropicSystemError::new(e.to_string()).into());
                            continue;
                        }
                    };

                    if status >= 400 {
                        if RETRYABLE_STATUS_CODES.contains(&status) || (500..600).contains(&status)
                        {
                            if let Some(seconds) = retry_after {
                                if attempt < self.max_retries {
                                    tokio::time::sleep(Duration::from_secs(seconds)).await;
                                }
                            }
                            if let Ok(error_body) = serde_json::from_str::<AnthropicApiErrorBody>(&body_str) {
                                last_error = Some(
                                    AnthropicApiError {
                                        status,
                                        error: error_body,
                                        http_response_body: Some(body_str),
                                    }
                                    .into(),
                                );
                                continue;
                            }
                            // Try parsing as {"type":"error","error":{...}} wrapper
                            if let Ok(wrapper) = serde_json::from_str::<Value>(&body_str) {
                                if let Some(inner) = wrapper.get("error") {
                                    if let Ok(error_body) = serde_json::from_value::<AnthropicApiErrorBody>(inner.clone()) {
                                        last_error = Some(
                                            AnthropicApiError {
                                                status,
                                                error: error_body,
                                                http_response_body: Some(body_str),
                                            }
                                            .into(),
                                        );
                                        continue;
                                    }
                                }
                            }
                            last_error =
                                Some(AnthropicHttpError::new(status, body_str).into());
                            continue;
                        }

                        // Non-retryable error
                        if let Ok(error_body) = serde_json::from_str::<AnthropicApiErrorBody>(&body_str) {
                            return Err(AnthropicApiError {
                                status,
                                error: error_body,
                                http_response_body: Some(body_str),
                            }
                            .into());
                        }
                        if let Ok(wrapper) = serde_json::from_str::<Value>(&body_str) {
                            if let Some(inner) = wrapper.get("error") {
                                if let Ok(error_body) = serde_json::from_value::<AnthropicApiErrorBody>(inner.clone()) {
                                    return Err(AnthropicApiError {
                                        status,
                                        error: error_body,
                                        http_response_body: Some(body_str),
                                    }
                                    .into());
                                }
                            }
                        }
                        return Err(AnthropicHttpError::new(status, body_str).into());
                    }

                    // Success
                    return serde_json::from_str(&body_str).map_err(|e| {
                        AnthropicSystemError::new(format!(
                            "Failed to parse response: {e}. Body: {body_str}"
                        ))
                        .into()
                    });
                }
                Err(e) => {
                    last_error = Some(e.into());
                    continue;
                }
            }
        }

        Err(last_error.unwrap_or_else(|| {
            AnthropicSystemError::new("Request failed after all retries".to_string()).into()
        }))
    }

    fn calculate_retry_delay(&self, attempt: u32) -> Duration {
        let base_ms = 500u64;
        let delay_ms = base_ms * 2u64.pow(attempt.saturating_sub(1));
        Duration::from_millis(delay_ms.min(30_000))
    }

    pub(crate) async fn send_get<R>(&self, path: &str) -> Result<R, AnthropicError>
    where
        R: for<'de> serde::Deserialize<'de>,
    {
        self.send_request::<R>(reqwest::Method::GET, path, None)
            .await
    }

    pub(crate) async fn send_post<P, R>(
        &self,
        path: &str,
        body: &P,
    ) -> Result<R, AnthropicError>
    where
        P: serde::Serialize,
        R: for<'de> serde::Deserialize<'de>,
    {
        let value = serde_json::to_value(body)?;
        self.send_request::<R>(reqwest::Method::POST, path, Some(&value))
            .await
    }

    pub(crate) async fn send_delete<R>(&self, path: &str) -> Result<R, AnthropicError>
    where
        R: for<'de> serde::Deserialize<'de>,
    {
        self.send_request::<R>(reqwest::Method::DELETE, path, None)
            .await
    }
}
