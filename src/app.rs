use serde::{Deserialize, Serialize};

use crate::{Content, Error, Publisher, Result};

/// The non-browser application in which the ad will be shown. Only applicable
/// and recommended for native apps (OpenRTB 2.5 section 3.2.14).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct App {
    /// Exchange-specific app ID. Recommended, not required.
    #[serde(skip_serializing_if = "crate::is_default")]
    pub id: String,
    /// App name.
    #[serde(skip_serializing_if = "crate::is_default")]
    pub name: String,
    /// Application bundle or package name (e.g. "com.foo.mygame").
    #[serde(skip_serializing_if = "crate::is_default")]
    pub bundle: String,
    /// Domain of the app (e.g. "mygame.foo.com").
    #[serde(skip_serializing_if = "crate::is_default")]
    pub domain: String,
    /// App store URL for an installed app.
    #[serde(rename = "storeurl", skip_serializing_if = "crate::is_default")]
    pub store_url: String,
    /// IAB content categories of the app.
    #[serde(skip_serializing_if = "crate::is_default")]
    pub cat: Vec<String>,
    /// IAB content categories that describe the current section of the app.
    #[serde(rename = "sectioncat", skip_serializing_if = "crate::is_default")]
    pub section_cat: Vec<String>,
    /// IAB content categories that describe the current page or view.
    #[serde(rename = "pagecat", skip_serializing_if = "crate::is_default")]
    pub page_cat: Vec<String>,
    /// Application version.
    #[serde(skip_serializing_if = "crate::is_default")]
    pub ver: String,
    /// Whether the app has a privacy policy (0 = no, 1 = yes).
    #[serde(rename = "privacypolicy", skip_serializing_if = "crate::is_default")]
    pub privacy_policy: i64,
    /// 0 = app is free, 1 = the app is a paid version.
    #[serde(skip_serializing_if = "crate::is_default")]
    pub paid: i64,
    /// Details about the publisher of the app.
    #[serde(skip_serializing_if = "crate::is_default")]
    pub publisher: Option<Publisher>,
    /// Details about the content within the app.
    #[serde(skip_serializing_if = "crate::is_default")]
    pub content: Option<Content>,
    /// Comma separated list of keywords about the app.
    #[serde(skip_serializing_if = "crate::is_default")]
    pub keywords: String,
    /// Placeholder for exchange-specific extensions.
    #[serde(skip_serializing_if = "crate::is_default")]
    pub ext: Option<serde_json::Value>,
}

impl App {
    /// Validates the app against OpenRTB 2.5: `privacypolicy` and `paid` must
    /// be 0 or 1. `id` is recommended by the spec, not required.
    pub fn validate(&self) -> Result<()> {
        if self.privacy_policy != 0 && self.privacy_policy != 1 {
            return Err(Error::InvalidPrivacyPolicy);
        }
        if self.paid != 0 && self.paid != 1 {
            return Err(Error::InvalidPaid);
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validate() {
        let cases = [
            (
                "valid app",
                App {
                    id: "test-app-1".into(),
                    privacy_policy: 1,
                    ..Default::default()
                },
                None,
            ),
            (
                "missing id is allowed",
                App {
                    bundle: "com.example.app".into(),
                    privacy_policy: 1,
                    ..Default::default()
                },
                None,
            ),
            (
                "invalid privacy policy",
                App {
                    id: "test-app-2".into(),
                    privacy_policy: 2,
                    ..Default::default()
                },
                Some(Error::InvalidPrivacyPolicy),
            ),
            (
                "invalid paid",
                App {
                    id: "test-app-3".into(),
                    privacy_policy: 1,
                    paid: 2,
                    ..Default::default()
                },
                Some(Error::InvalidPaid),
            ),
        ];
        for (name, app, want) in cases {
            assert_eq!(app.validate().err(), want, "{name}");
        }
    }

    #[test]
    fn from_json() {
        let app: App = serde_json::from_str(
            r#"{"id":"test-app-1","name":"Test App","bundle":"com.test.app","privacypolicy":1,"paid":0}"#,
        )
        .unwrap();
        assert_eq!(app.bundle, "com.test.app");
        app.validate().unwrap();
    }

    #[test]
    fn id_omitted_when_empty() {
        let json = serde_json::to_string(&App::default()).unwrap();
        assert_eq!(json, "{}");
    }
}
