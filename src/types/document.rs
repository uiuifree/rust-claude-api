use serde::{Deserialize, Serialize};

/// Document media types supported by the API.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum DocumentMediaType {
    #[serde(rename = "application/pdf")]
    Pdf,
}

/// Document source for document content blocks.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type")]
pub enum DocumentSource {
    #[serde(rename = "base64")]
    Base64 {
        media_type: DocumentMediaType,
        data: String,
    },
    #[serde(rename = "url")]
    Url {
        url: String,
    },
}

impl DocumentSource {
    /// Create a document source from base64-encoded data.
    pub fn base64(media_type: DocumentMediaType, data: impl Into<String>) -> Self {
        DocumentSource::Base64 {
            media_type,
            data: data.into(),
        }
    }

    /// Create a document source from a URL.
    pub fn url(url: impl Into<String>) -> Self {
        DocumentSource::Url { url: url.into() }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_document_source_base64() {
        let src = DocumentSource::base64(DocumentMediaType::Pdf, "base64data");
        let json = serde_json::to_value(&src).unwrap();
        assert_eq!(json["type"], "base64");
        assert_eq!(json["media_type"], "application/pdf");
        assert_eq!(json["data"], "base64data");
    }

    #[test]
    fn test_document_source_url() {
        let src = DocumentSource::url("https://example.com/doc.pdf");
        let json = serde_json::to_value(&src).unwrap();
        assert_eq!(json["type"], "url");
        assert_eq!(json["url"], "https://example.com/doc.pdf");
    }

    #[test]
    fn test_document_media_type_roundtrip() {
        let mt = DocumentMediaType::Pdf;
        let json = serde_json::to_string(&mt).unwrap();
        assert_eq!(json, r#""application/pdf""#);
        let deserialized: DocumentMediaType = serde_json::from_str(&json).unwrap();
        assert_eq!(deserialized, DocumentMediaType::Pdf);
    }
}
