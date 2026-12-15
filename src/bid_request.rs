use std::collections::HashSet;

use serde::{Deserialize, Serialize};

use crate::{App, Device, Error, Imp, Regs, Result, Site, Source, User};

/// The top-level bid request object (OpenRTB 2.5 section 3.2.1).
///
/// `id` and `imp` are required. Exactly one of `site` or `app` should be
/// present.
///
/// ```
/// use rust_rtb::{Banner, BidRequest, Imp, Site};
///
/// let req = BidRequest {
///     id: "req-1".into(),
///     imp: vec![Imp {
///         id: "imp-1".into(),
///         banner: Some(Banner { w: 300, h: 250, ..Default::default() }),
///         ..Default::default()
///     }],
///     site: Some(Site {
///         id: "site-1".into(),
///         domain: "example.com".into(),
///         ..Default::default()
///     }),
///     ..Default::default()
/// };
/// req.validate()?;
///
/// assert_eq!(
///     serde_json::to_string(&req)?,
///     r#"{"id":"req-1","imp":[{"id":"imp-1","banner":{"w":300,"h":250}}],"site":{"id":"site-1","domain":"example.com"}}"#
/// );
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct BidRequest {
    /// Unique ID of the bid request, provided by the exchange. Required.
    pub id: String,
    /// Impressions offered. At least one is required.
    pub imp: Vec<Imp>,
    /// Details about the website calling for the impression.
    #[serde(skip_serializing_if = "crate::is_default")]
    pub site: Option<Site>,
    /// Details about the application calling for the impression.
    #[serde(skip_serializing_if = "crate::is_default")]
    pub app: Option<App>,
    /// Details about the user's device to which the impression will be
    /// delivered.
    #[serde(skip_serializing_if = "crate::is_default")]
    pub device: Option<Device>,
    /// Details about the human user of the device.
    #[serde(skip_serializing_if = "crate::is_default")]
    pub user: Option<User>,
    /// Test mode, in which auctions are not billable (0 = live, 1 = test).
    #[serde(skip_serializing_if = "crate::is_default")]
    pub test: i64,
    /// Auction type (1 = first price, 2 = second price plus). The spec
    /// default is 2.
    #[serde(skip_serializing_if = "crate::is_default")]
    pub at: i64,
    /// Maximum time in milliseconds the exchange allows for bids to be
    /// received, including internet latency.
    #[serde(rename = "tmax", skip_serializing_if = "crate::is_default")]
    pub t_max: i64,
    /// Allowed list of buyer seats allowed to bid on this impression.
    #[serde(rename = "wseat", skip_serializing_if = "crate::is_default")]
    pub w_seat: Vec<String>,
    /// Block list of buyer seats restricted from bidding on this impression.
    #[serde(rename = "bseat", skip_serializing_if = "crate::is_default")]
    pub b_seat: Vec<String>,
    /// Whether the exchange can verify that the impressions offered represent
    /// all of the impressions available in context (0 = no or unknown,
    /// 1 = yes).
    #[serde(rename = "allimps", skip_serializing_if = "crate::is_default")]
    pub all_imps: i64,
    /// Allowed currencies for bids using ISO-4217 alpha codes.
    #[serde(skip_serializing_if = "crate::is_default")]
    pub cur: Vec<String>,
    /// Allowed languages for creatives using ISO-639-1-alpha-2.
    #[serde(rename = "wlang", skip_serializing_if = "crate::is_default")]
    pub w_lang: Vec<String>,
    /// Blocked advertiser categories using the IAB content categories.
    #[serde(rename = "bcat", skip_serializing_if = "crate::is_default")]
    pub b_cat: Vec<String>,
    /// Block list of advertisers by their domains (e.g. "ford.com").
    #[serde(rename = "badv", skip_serializing_if = "crate::is_default")]
    pub b_adv: Vec<String>,
    /// Block list of applications by their platform-specific exchange-
    /// independent application identifiers.
    #[serde(rename = "bapp", skip_serializing_if = "crate::is_default")]
    pub b_app: Vec<String>,
    /// Data about the inventory source and which entity makes the final
    /// decision.
    #[serde(skip_serializing_if = "crate::is_default")]
    pub source: Option<Source>,
    /// Industry, legal, or governmental regulations in force for this request.
    #[serde(skip_serializing_if = "crate::is_default")]
    pub regs: Option<Regs>,
    /// Placeholder for exchange-specific extensions.
    #[serde(skip_serializing_if = "crate::is_default")]
    pub ext: Option<serde_json::Value>,
}

impl BidRequest {
    /// Validates the bid request against OpenRTB 2.5.
    ///
    /// `id` and at least one impression are required; exactly one of `site`
    /// or `app` must be present; impression IDs must be unique (section
    /// 3.2.4). The `app` object and every impression are validated too.
    pub fn validate(&self) -> Result<()> {
        if self.id.is_empty() {
            return Err(Error::MissingId);
        }
        if self.imp.is_empty() {
            return Err(Error::MissingImp);
        }
        match (&self.site, &self.app) {
            (Some(_), Some(_)) => return Err(Error::SiteAndApp),
            (None, None) => return Err(Error::MissingSiteOrApp),
            _ => {}
        }
        if let Some(app) = &self.app {
            app.validate().map_err(Error::wrap(Error::InvalidApp))?;
        }

        let mut seen = HashSet::with_capacity(self.imp.len());
        for imp in &self.imp {
            imp.validate().map_err(Error::wrap(Error::InvalidImp))?;
            if !seen.insert(imp.id.as_str()) {
                return Err(Error::DuplicateImpId(imp.id.clone()));
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Banner;

    fn imp(id: &str) -> Imp {
        Imp {
            id: id.into(),
            banner: Some(Banner {
                w: 300,
                h: 250,
                ..Default::default()
            }),
            ..Default::default()
        }
    }

    fn base() -> BidRequest {
        BidRequest {
            id: "req-1".into(),
            imp: vec![imp("imp-1")],
            site: Some(Site::default()),
            ..Default::default()
        }
    }

    #[test]
    fn validate() {
        let cases: Vec<(&str, BidRequest, Option<Error>)> = vec![
            ("valid request with site", base(), None),
            (
                "valid request with app",
                BidRequest {
                    site: None,
                    app: Some(App {
                        bundle: "com.example".into(),
                        ..Default::default()
                    }),
                    ..base()
                },
                None,
            ),
            (
                "missing id",
                BidRequest {
                    id: String::new(),
                    ..base()
                },
                Some(Error::MissingId),
            ),
            (
                "missing impressions",
                BidRequest {
                    imp: vec![],
                    ..base()
                },
                Some(Error::MissingImp),
            ),
            (
                "both site and app",
                BidRequest {
                    app: Some(App::default()),
                    ..base()
                },
                Some(Error::SiteAndApp),
            ),
            (
                "neither site nor app",
                BidRequest {
                    site: None,
                    ..base()
                },
                Some(Error::MissingSiteOrApp),
            ),
            (
                "invalid app",
                BidRequest {
                    site: None,
                    app: Some(App {
                        paid: 2,
                        ..Default::default()
                    }),
                    ..base()
                },
                Some(Error::InvalidPaid),
            ),
            (
                "duplicate impression ids",
                BidRequest {
                    imp: vec![imp("imp-1"), imp("imp-1")],
                    ..base()
                },
                Some(Error::DuplicateImpId("imp-1".into())),
            ),
            (
                "invalid impression",
                BidRequest {
                    imp: vec![Imp {
                        id: "imp-1".into(),
                        ..Default::default()
                    }],
                    ..base()
                },
                Some(Error::NoMediaPresent),
            ),
        ];

        for (name, req, want) in cases {
            let got = req.validate().err();
            assert_eq!(got.as_ref().map(Error::root_cause), want.as_ref(), "{name}");
        }
    }

    #[test]
    fn error_messages() {
        let err = BidRequest {
            imp: vec![Imp {
                id: "imp-1".into(),
                ..Default::default()
            }],
            ..base()
        }
        .validate()
        .unwrap_err();
        assert_eq!(
            err.to_string(),
            "invalid impression: impression must have at least one of: banner, video, audio, or native"
        );

        let err = BidRequest {
            site: None,
            app: Some(App {
                paid: 2,
                ..Default::default()
            }),
            ..base()
        }
        .validate()
        .unwrap_err();
        assert_eq!(
            err.to_string(),
            "invalid app: app paid field must be 0 or 1"
        );
    }

    #[test]
    fn missing_required_fields_deserialize_then_fail_validation() {
        let req: BidRequest = serde_json::from_str("{}").unwrap();
        assert_eq!(req.validate(), Err(Error::MissingId));
    }
}
