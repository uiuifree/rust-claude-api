use crate::error::AnthropicError;
use crate::types::file::{FileListResponse, FileMetadata};
use crate::AnthropicClient;

impl AnthropicClient {
    /// Upload a file.
    ///
    /// POST /v1/files
    pub async fn files_upload(
        &self,
        filename: &str,
        content: Vec<u8>,
        mime_type: &str,
    ) -> Result<FileMetadata, AnthropicError> {
        let url = self.build_url("/v1/files");
        let part = reqwest::multipart::Part::bytes(content)
            .file_name(filename.to_string())
            .mime_str(mime_type)
            .map_err(|e| {
                crate::error::AnthropicSystemError::new(format!("Invalid MIME type: {e}"))
            })?;

        let form = reqwest::multipart::Form::new().part("file", part);

        let response = self
            .http_client
            .post(&url)
            .header("x-api-key", &self.api_key)
            .header("anthropic-version", &self.anthropic_version)
            .multipart(form)
            .send()
            .await?;

        let status = response.status().as_u16();
        let body = response.text().await.unwrap_or_default();

        if status >= 400 {
            if let Ok(error_body) =
                serde_json::from_str::<crate::error::AnthropicApiErrorBody>(&body)
            {
                return Err(crate::error::AnthropicApiError {
                    status,
                    error: error_body,
                    http_response_body: Some(body),
                }
                .into());
            }
            return Err(crate::error::AnthropicHttpError::new(status, body).into());
        }

        serde_json::from_str(&body).map_err(|e| {
            crate::error::AnthropicSystemError::new(format!(
                "Failed to parse response: {e}. Body: {body}"
            ))
            .into()
        })
    }

    /// Get file metadata.
    ///
    /// GET /v1/files/{file_id}
    pub async fn files_get(&self, file_id: &str) -> Result<FileMetadata, AnthropicError> {
        self.send_get(&format!("/v1/files/{file_id}")).await
    }

    /// List files.
    ///
    /// GET /v1/files
    pub async fn files_list(&self) -> Result<FileListResponse, AnthropicError> {
        self.send_get("/v1/files").await
    }

    /// List files with pagination parameters.
    pub async fn files_list_with_params(
        &self,
        limit: Option<u32>,
        after_id: Option<&str>,
        before_id: Option<&str>,
    ) -> Result<FileListResponse, AnthropicError> {
        let mut params = Vec::new();
        if let Some(limit) = limit {
            params.push(format!("limit={limit}"));
        }
        if let Some(after_id) = after_id {
            params.push(format!("after_id={after_id}"));
        }
        if let Some(before_id) = before_id {
            params.push(format!("before_id={before_id}"));
        }
        let path = if params.is_empty() {
            "/v1/files".to_string()
        } else {
            format!("/v1/files?{}", params.join("&"))
        };
        self.send_get(&path).await
    }

    /// Delete a file.
    ///
    /// DELETE /v1/files/{file_id}
    pub async fn files_delete(&self, file_id: &str) -> Result<FileMetadata, AnthropicError> {
        self.send_delete(&format!("/v1/files/{file_id}")).await
    }

    /// List all files, automatically handling pagination.
    pub async fn files_list_all(&self) -> Result<Vec<FileMetadata>, AnthropicError> {
        let mut all_files = Vec::new();
        let mut after_id: Option<String> = None;

        loop {
            let response = self
                .files_list_with_params(Some(100), after_id.as_deref(), None)
                .await?;
            all_files.extend(response.data);
            if !response.has_more {
                break;
            }
            after_id = response.last_id;
            if after_id.is_none() {
                break;
            }
        }

        Ok(all_files)
    }
}
