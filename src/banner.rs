use serde::{Deserialize, Serialize};

use crate::{Error, Format, Result};

/// The most general type of impression: a rectangular display placement, or a
/// companion ad for video or audio (OpenRTB 2.5 section 3.2.6).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Banner {
    /// Permitted banner sizes. Recommended if `w`/`h` are not set.
    #[serde(skip_serializing_if = "crate::is_default")]
    pub format: Vec<Format>,
    /// Exact width in device independent pixels.
    #[serde(skip_serializing_if = "crate::is_default")]
    pub w: i64,
    /// Exact height in device independent pixels.
    #[serde(skip_serializing_if = "crate::is_default")]
    pub h: i64,
    /// Maximum width. Deprecated in OpenRTB 2.5 in favor of `format`.
    #[serde(rename = "wmax", skip_serializing_if = "crate::is_default")]
    pub w_max: i64,
    /// Maximum height. Deprecated in OpenRTB 2.5 in favor of `format`.
    #[serde(rename = "hmax", skip_serializing_if = "crate::is_default")]
    pub h_max: i64,
    /// Minimum width. Deprecated in OpenRTB 2.5 in favor of `format`.
    #[serde(rename = "wmin", skip_serializing_if = "crate::is_default")]
    pub w_min: i64,
    /// Minimum height. Deprecated in OpenRTB 2.5 in favor of `format`.
    #[serde(rename = "hmin", skip_serializing_if = "crate::is_default")]
    pub h_min: i64,
    /// Blocked banner ad types (OpenRTB 2.5 list 5.2).
    #[serde(rename = "btype", skip_serializing_if = "crate::is_default")]
    pub b_type: Vec<i64>,
    /// Blocked creative attributes (OpenRTB 2.5 list 5.3).
    #[serde(rename = "battr", skip_serializing_if = "crate::is_default")]
    pub b_attr: Vec<i64>,
    /// Ad position on screen (OpenRTB 2.5 list 5.4).
    #[serde(skip_serializing_if = "crate::is_default")]
    pub pos: i64,
    /// Content MIME types supported.
    #[serde(skip_serializing_if = "crate::is_default")]
    pub mimes: Vec<String>,
    /// Whether the banner is in the top frame (0 = no, 1 = yes).
    #[serde(rename = "topframe", skip_serializing_if = "crate::is_default")]
    pub top_frame: i64,
    /// Directions in which the banner may expand (OpenRTB 2.5 list 5.5).
    #[serde(rename = "expdir", skip_serializing_if = "crate::is_default")]
    pub exp_dir: Vec<i64>,
    /// Supported API frameworks (OpenRTB 2.5 list 5.6).
    #[serde(skip_serializing_if = "crate::is_default")]
    pub api: Vec<i64>,
    /// Unique identifier for this banner object, used when it is a companion.
    #[serde(skip_serializing_if = "crate::is_default")]
    pub id: String,
    /// Companion rendering mode (0 = concurrent, 1 = end-card).
    #[serde(skip_serializing_if = "crate::is_default")]
    pub vcm: i64,
    /// Placeholder for exchange-specific extensions.
    #[serde(skip_serializing_if = "crate::is_default")]
    pub ext: Option<serde_json::Value>,
}

impl Banner {
    /// Validates the banner against OpenRTB 2.5: either `w`/`h` or at least
    /// one `format` must be set, `topframe` and `vcm` must be 0 or 1, and every
    /// `expdir` value must be 1 to 6.
    pub fn validate(&self) -> Result<()> {
        if self.w == 0 && self.h == 0 && self.format.is_empty() {
            return Err(Error::InvalidBannerDimensions);
        }
        if self.top_frame != 0 && self.top_frame != 1 {
            return Err(Error::InvalidTopFrame);
        }
        if self.vcm != 0 && self.vcm != 1 {
            return Err(Error::InvalidVcm);
        }
        if self.exp_dir.iter().any(|d| !(1..=6).contains(d)) {
            return Err(Error::InvalidExpDir);
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sized() -> Banner {
        Banner {
            w: 300,
            h: 250,
            ..Default::default()
        }
    }

    #[test]
    fn validate() {
        let cases = [
            ("valid banner with w/h", sized(), None),
            (
                "valid banner with format",
                Banner {
                    format: vec![Format {
                        w: 300,
                        h: 250,
                        ..Default::default()
                    }],
                    ..Default::default()
                },
                None,
            ),
            (
                "invalid dimensions",
                Banner::default(),
                Some(Error::InvalidBannerDimensions),
            ),
            (
                "invalid topframe",
                Banner {
                    top_frame: 2,
                    ..sized()
                },
                Some(Error::InvalidTopFrame),
            ),
            (
                "invalid vcm",
                Banner { vcm: 2, ..sized() },
                Some(Error::InvalidVcm),
            ),
            (
                "valid expdir",
                Banner {
                    exp_dir: vec![1, 5],
                    ..sized()
                },
                None,
            ),
            (
                "invalid expdir high",
                Banner {
                    exp_dir: vec![1, 7],
                    ..sized()
                },
                Some(Error::InvalidExpDir),
            ),
            (
                "invalid expdir zero",
                Banner {
                    exp_dir: vec![0],
                    ..sized()
                },
                Some(Error::InvalidExpDir),
            ),
        ];
        for (name, banner, want) in cases {
            assert_eq!(banner.validate().err(), want, "{name}");
        }
    }

    #[test]
    fn from_json() {
        let banner: Banner = serde_json::from_str(
            r#"{"w":300,"h":250,"id":"test_banner","topframe":1,"vcm":0,"expdir":[1,2]}"#,
        )
        .unwrap();
        assert_eq!(banner.exp_dir, vec![1, 2]);
        banner.validate().unwrap();
    }

    #[test]
    fn ratio_format_omits_zero_size() {
        let f = Format {
            w_ratio: 16,
            h_ratio: 9,
            w_min: 160,
            ..Default::default()
        };
        assert_eq!(
            serde_json::to_string(&f).unwrap(),
            r#"{"wratio":16,"hratio":9,"wmin":160}"#
        );
    }
}
