use serde::{Deserialize, Serialize};

use crate::{Error, Result};

/// A native type impression, whose request payload follows the OpenRTB
/// Dynamic Native Ads API (OpenRTB 2.5 section 3.2.9).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Native {
    /// Request payload complying with the Native Ad Specification, as a
    /// JSON-encoded string. Required.
    pub request: String,
    /// Version of the Dynamic Native Ads API to which `request` complies.
    #[serde(skip_serializing_if = "crate::is_default")]
    pub ver: String,
    /// Supported API frameworks (OpenRTB 2.5 list 5.6).
    #[serde(skip_serializing_if = "crate::is_default")]
    pub api: Vec<i64>,
    /// Blocked creative attributes (OpenRTB 2.5 list 5.3).
    #[serde(rename = "battr", skip_serializing_if = "crate::is_default")]
    pub b_attr: Vec<i64>,
    /// Placeholder for exchange-specific extensions.
    #[serde(skip_serializing_if = "crate::is_default")]
    pub ext: Option<serde_json::Value>,
}

impl Native {
    /// Validates the native object against OpenRTB 2.5: `request` is required.
    pub fn validate(&self) -> Result<()> {
        if self.request.is_empty() {
            return Err(Error::MissingRequest);
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validate() {
        let valid = Native {
            request: "native_request_string".into(),
            ver: "1.0".into(),
            api: vec![1, 2],
            b_attr: vec![1, 2, 3],
            ..Default::default()
        };
        assert_eq!(valid.validate(), Ok(()));

        let missing = Native {
            request: String::new(),
            ..valid
        };
        assert_eq!(missing.validate(), Err(Error::MissingRequest));
    }

    #[test]
    fn from_json_with_ext() {
        let native: Native = serde_json::from_str(
            r#"{"request":"native_request_string","ver":"1.0","api":[1,2],"battr":[1,2,3],"ext":{"custom_field":"value"}}"#,
        )
        .unwrap();
        assert_eq!(native.ext.as_ref().unwrap()["custom_field"], "value");
        native.validate().unwrap();
    }
}
