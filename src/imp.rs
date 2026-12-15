use serde::{Deserialize, Serialize};

use crate::{Audio, Banner, Error, Metric, Native, Pmp, Result, Video};

/// An ad placement or impression being auctioned. A single bid request can
/// include multiple `Imp` objects (OpenRTB 2.5 section 3.2.4).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Imp {
    /// Unique identifier for this impression within the bid request. Required.
    pub id: String,
    /// Metrics associated with this impression.
    #[serde(skip_serializing_if = "crate::is_default")]
    pub metric: Vec<Metric>,
    /// Present if this impression is offered as a banner ad opportunity.
    #[serde(skip_serializing_if = "crate::is_default")]
    pub banner: Option<Banner>,
    /// Present if this impression is offered as a video ad opportunity.
    #[serde(skip_serializing_if = "crate::is_default")]
    pub video: Option<Video>,
    /// Present if this impression is offered as an audio ad opportunity.
    #[serde(skip_serializing_if = "crate::is_default")]
    pub audio: Option<Audio>,
    /// Present if this impression is offered as a native ad opportunity.
    #[serde(skip_serializing_if = "crate::is_default")]
    pub native: Option<Native>,
    /// Private marketplace deals in effect for this impression.
    #[serde(skip_serializing_if = "crate::is_default")]
    pub pmp: Option<Pmp>,
    /// Name of the ad mediation partner, SDK technology, or player responsible
    /// for rendering the ad.
    #[serde(rename = "displaymanager", skip_serializing_if = "crate::is_default")]
    pub display_manager: String,
    /// Version of the display manager.
    #[serde(
        rename = "displaymanagerver",
        skip_serializing_if = "crate::is_default"
    )]
    pub display_manager_ver: String,
    /// 1 = the ad is interstitial or full screen, 0 = not interstitial.
    #[serde(skip_serializing_if = "crate::is_default")]
    pub instl: i64,
    /// Identifier for the specific ad placement or ad tag.
    #[serde(rename = "tagid", skip_serializing_if = "crate::is_default")]
    pub tag_id: String,
    /// Minimum bid for this impression expressed in CPM.
    #[serde(rename = "bidfloor", skip_serializing_if = "crate::is_default")]
    pub bid_floor: f64,
    /// Currency of `bidfloor` using ISO-4217 alpha codes.
    #[serde(rename = "bidfloorcur", skip_serializing_if = "crate::is_default")]
    pub bid_floor_cur: String,
    /// Type of browser opened upon clicking the creative in an app
    /// (0 = embedded, 1 = native).
    #[serde(rename = "clickbrowser", skip_serializing_if = "crate::is_default")]
    pub click_browser: i64,
    /// Whether the impression requires secure HTTPS URL creative assets and
    /// markup (0 = non-secure, 1 = secure).
    #[serde(skip_serializing_if = "crate::is_default")]
    pub secure: i64,
    /// Names of supported iframe busters.
    #[serde(rename = "iframebuster", skip_serializing_if = "crate::is_default")]
    pub iframe_buster: Vec<String>,
    /// Advisory number of seconds that may elapse between the auction and the
    /// actual impression.
    #[serde(skip_serializing_if = "crate::is_default")]
    pub exp: i64,
    /// Placeholder for exchange-specific extensions.
    #[serde(skip_serializing_if = "crate::is_default")]
    pub ext: Option<serde_json::Value>,
}

impl Imp {
    /// Validates the impression against OpenRTB 2.5.
    ///
    /// `id` is required; `instl`, `clickbrowser` and `secure` must be 0 or 1;
    /// `bidfloor` must be non-negative and carry a `bidfloorcur` when
    /// positive; at least one of banner, video, audio or native must be
    /// present (more than one signals a multi-format impression). Every nested
    /// media object, metric and private marketplace deal is validated too.
    pub fn validate(&self) -> Result<()> {
        if self.id.is_empty() {
            return Err(Error::ImpMissingId);
        }
        if self.instl != 0 && self.instl != 1 {
            return Err(Error::InvalidInstl);
        }
        if self.click_browser != 0 && self.click_browser != 1 {
            return Err(Error::InvalidClickBrowser);
        }
        if self.secure != 0 && self.secure != 1 {
            return Err(Error::InvalidSecure);
        }
        if self.bid_floor < 0.0 {
            return Err(Error::InvalidBidFloor);
        }
        if self.bid_floor > 0.0 && self.bid_floor_cur.is_empty() {
            return Err(Error::MissingBidFloorCur);
        }

        if self.banner.is_none()
            && self.video.is_none()
            && self.audio.is_none()
            && self.native.is_none()
        {
            return Err(Error::NoMediaPresent);
        }

        if let Some(banner) = &self.banner {
            banner
                .validate()
                .map_err(Error::wrap(Error::InvalidBanner))?;
        }
        if let Some(video) = &self.video {
            video.validate().map_err(Error::wrap(Error::InvalidVideo))?;
        }
        if let Some(audio) = &self.audio {
            audio.validate().map_err(Error::wrap(Error::InvalidAudio))?;
        }
        if let Some(native) = &self.native {
            native
                .validate()
                .map_err(Error::wrap(Error::InvalidNative))?;
        }
        for metric in &self.metric {
            metric
                .validate()
                .map_err(Error::wrap(Error::InvalidMetric))?;
        }
        if let Some(pmp) = &self.pmp {
            for deal in &pmp.deals {
                deal.validate().map_err(Error::wrap(Error::InvalidDeal))?;
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Deal;

    fn banner() -> Option<Banner> {
        Some(Banner {
            w: 300,
            h: 250,
            ..Default::default()
        })
    }

    fn video() -> Option<Video> {
        Some(Video {
            mimes: vec!["video/mp4".into()],
            w: 640,
            h: 480,
            ..Default::default()
        })
    }

    fn imp(id: &str) -> Imp {
        Imp {
            id: id.into(),
            ..Default::default()
        }
    }

    #[test]
    fn validate() {
        let cases: Vec<(&str, Imp, Option<Error>)> = vec![
            (
                "valid banner impression",
                Imp {
                    banner: banner(),
                    ..imp("1")
                },
                None,
            ),
            (
                "valid video impression",
                Imp {
                    video: video(),
                    ..imp("2")
                },
                None,
            ),
            (
                "valid audio impression",
                Imp {
                    audio: Some(Audio {
                        mimes: vec!["audio/mp3".into()],
                        ..Default::default()
                    }),
                    ..imp("3")
                },
                None,
            ),
            (
                "valid native impression",
                Imp {
                    native: Some(Native {
                        request: "{}".into(),
                        ..Default::default()
                    }),
                    ..imp("4")
                },
                None,
            ),
            (
                "valid multi-format impression",
                Imp {
                    banner: banner(),
                    video: video(),
                    ..imp("5")
                },
                None,
            ),
            (
                "valid impression with metrics and deals",
                Imp {
                    banner: banner(),
                    metric: vec![Metric {
                        kind: "viewability".into(),
                        value: 0.7,
                        vendor: "v".into(),
                        ..Default::default()
                    }],
                    pmp: Some(Pmp {
                        private_auction: 1,
                        deals: vec![Deal {
                            id: "deal-1".into(),
                            ..Default::default()
                        }],
                        ..Default::default()
                    }),
                    ..imp("6")
                },
                None,
            ),
            (
                "missing ID",
                Imp {
                    banner: banner(),
                    ..imp("")
                },
                Some(Error::ImpMissingId),
            ),
            (
                "invalid instl value",
                Imp {
                    instl: 2,
                    banner: banner(),
                    ..imp("7")
                },
                Some(Error::InvalidInstl),
            ),
            (
                "invalid clickbrowser value",
                Imp {
                    click_browser: 2,
                    banner: banner(),
                    ..imp("8")
                },
                Some(Error::InvalidClickBrowser),
            ),
            (
                "invalid secure value",
                Imp {
                    secure: 2,
                    banner: banner(),
                    ..imp("9")
                },
                Some(Error::InvalidSecure),
            ),
            (
                "negative bidfloor",
                Imp {
                    bid_floor: -1.0,
                    banner: banner(),
                    ..imp("10")
                },
                Some(Error::InvalidBidFloor),
            ),
            (
                "missing bidfloorcur with non-zero bidfloor",
                Imp {
                    bid_floor: 1.0,
                    banner: banner(),
                    ..imp("11")
                },
                Some(Error::MissingBidFloorCur),
            ),
            ("no media present", imp("12"), Some(Error::NoMediaPresent)),
            (
                "invalid nested banner",
                Imp {
                    banner: Some(Banner::default()),
                    ..imp("13")
                },
                Some(Error::InvalidBannerDimensions),
            ),
            (
                "invalid nested video",
                Imp {
                    video: Some(Video::default()),
                    ..imp("14")
                },
                Some(Error::MissingMimesVideo),
            ),
            (
                "invalid nested audio",
                Imp {
                    audio: Some(Audio::default()),
                    ..imp("15")
                },
                Some(Error::MissingMimesAudio),
            ),
            (
                "invalid nested native",
                Imp {
                    native: Some(Native::default()),
                    ..imp("16")
                },
                Some(Error::MissingRequest),
            ),
            (
                "invalid nested metric",
                Imp {
                    banner: banner(),
                    metric: vec![Metric {
                        value: 0.5,
                        ..Default::default()
                    }],
                    ..imp("17")
                },
                Some(Error::MissingType),
            ),
            (
                "invalid nested deal",
                Imp {
                    banner: banner(),
                    pmp: Some(Pmp {
                        deals: vec![Deal::default()],
                        ..Default::default()
                    }),
                    ..imp("18")
                },
                Some(Error::MissingDealId),
            ),
        ];

        for (name, imp, want) in cases {
            let got = imp.validate().err();
            assert_eq!(got.as_ref().map(Error::root_cause), want.as_ref(), "{name}");
        }
    }

    #[test]
    fn nested_error_context() {
        let err = Imp {
            banner: Some(Banner::default()),
            ..imp("1")
        }
        .validate()
        .unwrap_err();
        assert_eq!(
            err,
            Error::InvalidBanner(Box::new(Error::InvalidBannerDimensions))
        );
        assert_eq!(
            err.to_string(),
            "invalid banner: banner must have either w/h or format specified"
        );
    }

    #[test]
    fn from_json() {
        let imp: Imp = serde_json::from_str(
            r#"{"id":"test-imp-1","banner":{"w":300,"h":250},"bidfloor":1.0,"bidfloorcur":"USD"}"#,
        )
        .unwrap();
        imp.validate().unwrap();
    }
}
