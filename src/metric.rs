use serde::{Deserialize, Serialize};

use crate::{Error, Result};

/// Insight into the impression such as viewability or click-through rate, as
/// measured by a named vendor (OpenRTB 2.5 section 3.2.5).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Metric {
    /// Type of metric being presented (e.g. "viewability"). Required.
    #[serde(rename = "type")]
    pub kind: String,
    /// Value of the metric, typically a probability between 0.0 and 1.0.
    /// Required. A value of 0.0 is valid.
    pub value: f64,
    /// Source of the value ("EXCHANGE" for the exchange itself).
    #[serde(skip_serializing_if = "crate::is_default")]
    pub vendor: String,
    /// Placeholder for exchange-specific extensions.
    #[serde(skip_serializing_if = "crate::is_default")]
    pub ext: Option<serde_json::Value>,
}

impl Metric {
    /// Validates the metric against OpenRTB 2.5: `type` is required.
    pub fn validate(&self) -> Result<()> {
        if self.kind.is_empty() {
            return Err(Error::MissingType);
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validate() {
        let valid = Metric {
            kind: "viewability".into(),
            value: 0.85,
            vendor: "vendor1".into(),
            ..Default::default()
        };
        assert_eq!(valid.validate(), Ok(()));

        let zero = Metric {
            value: 0.0,
            ..valid.clone()
        };
        assert_eq!(zero.validate(), Ok(()), "zero value is valid");

        let missing = Metric {
            kind: String::new(),
            ..valid
        };
        assert_eq!(missing.validate(), Err(Error::MissingType));
    }

    #[test]
    fn json() {
        let m: Metric =
            serde_json::from_str(r#"{"type":"viewability","value":0.85,"vendor":"vendor1"}"#)
                .unwrap();
        assert_eq!(m.kind, "viewability");
        m.validate().unwrap();

        let zero = Metric {
            kind: "viewability".into(),
            ..Default::default()
        };
        assert_eq!(
            serde_json::to_string(&zero).unwrap(),
            r#"{"type":"viewability","value":0.0}"#
        );
    }
}
