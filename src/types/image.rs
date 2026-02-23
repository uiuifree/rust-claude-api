use serde::{Deserialize, Serialize};

/// Image media types supported by the API.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum ImageMediaType {
    #[serde(rename = "image/jpeg")]
    Jpeg,
    #[serde(rename = "image/png")]
    Png,
    #[serde(rename = "image/gif")]
    Gif,
    #[serde(rename = "image/webp")]
    Webp,
}

/// Image source for vision content blocks.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type")]
pub enum ImageSource {
    #[serde(rename = "base64")]
    Base64 {
        media_type: ImageMediaType,
        data: String,
    },
    #[serde(rename = "url")]
    Url {
        url: String,
    },
}

impl ImageSource {
    /// Create an image source from base64-encoded data.
    pub fn base64(media_type: ImageMediaType, data: impl Into<String>) -> Self {
        ImageSource::Base64 {
            media_type,
            data: data.into(),
        }
    }

    /// Create an image source from a URL.
    pub fn url(url: impl Into<String>) -> Self {
        ImageSource::Url { url: url.into() }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_image_source_base64() {
        let src = ImageSource::base64(ImageMediaType::Jpeg, "abc123");
        let json = serde_json::to_value(&src).unwrap();
        assert_eq!(json["type"], "base64");
        assert_eq!(json["media_type"], "image/jpeg");
        assert_eq!(json["data"], "abc123");
    }

    #[test]
    fn test_image_source_url() {
        let src = ImageSource::url("https://example.com/img.png");
        let json = serde_json::to_value(&src).unwrap();
        assert_eq!(json["type"], "url");
        assert_eq!(json["url"], "https://example.com/img.png");
    }

    #[test]
    fn test_image_media_type_roundtrip() {
        let mt = ImageMediaType::Png;
        let json = serde_json::to_string(&mt).unwrap();
        assert_eq!(json, r#""image/png""#);
        let deserialized: ImageMediaType = serde_json::from_str(&json).unwrap();
        assert_eq!(deserialized, ImageMediaType::Png);
    }
}
