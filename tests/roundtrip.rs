//! Round-trip and wire-format tests covering every object in the request and
//! response trees.

use rust_rtb::*;
use serde_json::Value;

fn s(v: &str) -> String {
    v.to_string()
}

fn full_bid_request() -> BidRequest {
    BidRequest {
        id: s("req-1"),
        imp: vec![Imp {
            id: s("imp-1"),
            metric: vec![Metric {
                kind: s("viewability"),
                value: 0.85,
                vendor: s("vendor"),
                ..Default::default()
            }],
            banner: Some(Banner {
                format: vec![
                    Format {
                        w: 300,
                        h: 250,
                        ..Default::default()
                    },
                    Format {
                        w_ratio: 16,
                        h_ratio: 9,
                        w_min: 160,
                        ..Default::default()
                    },
                ],
                w: 300,
                h: 250,
                b_type: vec![4],
                b_attr: vec![1, 3],
                pos: 1,
                mimes: vec![s("image/jpeg")],
                exp_dir: vec![2, 4],
                api: vec![3, 5],
                id: s("banner-1"),
                ..Default::default()
            }),
            video: Some(Video {
                mimes: vec![s("video/mp4")],
                min_duration: 5,
                max_duration: 30,
                protocols: vec![2, 3],
                w: 640,
                h: 480,
                placement: 1,
                linearity: 1,
                skip: 1,
                playback_method: vec![1],
                companion_ad: vec![Banner {
                    w: 300,
                    h: 250,
                    ..Default::default()
                }],
                ..Default::default()
            }),
            audio: Some(Audio {
                mimes: vec![s("audio/mp3")],
                feed: 1,
                nvol: 2,
                ..Default::default()
            }),
            native: Some(Native {
                request: s(r#"{"ver":"1.2"}"#),
                ver: s("1.2"),
                ..Default::default()
            }),
            pmp: Some(Pmp {
                private_auction: 1,
                deals: vec![Deal {
                    id: s("deal-1"),
                    bid_floor: 2.5,
                    bid_floor_cur: s("USD"),
                    at: 1,
                    w_seat: vec![s("seat-1")],
                    wa_domain: vec![s("advertiser.com")],
                    ..Default::default()
                }],
                ..Default::default()
            }),
            display_manager: s("sdk"),
            display_manager_ver: s("1.0"),
            instl: 1,
            tag_id: s("tag-1"),
            bid_floor: 1.25,
            bid_floor_cur: s("USD"),
            secure: 1,
            exp: 300,
            ..Default::default()
        }],
        site: Some(Site {
            id: s("site-1"),
            name: s("Example"),
            domain: s("example.com"),
            cat: vec![s("IAB1")],
            page: s("https://example.com/page"),
            referrer: s("https://ref.example.com"),
            mobile: 1,
            privacy_policy: 1,
            publisher: Some(Publisher {
                id: s("pub-1"),
                name: s("Publisher"),
                domain: s("pub.example.com"),
                ..Default::default()
            }),
            content: Some(Content {
                id: s("content-1"),
                title: s("Title"),
                producer: Some(Producer {
                    id: s("prod-1"),
                    name: s("Producer"),
                    ..Default::default()
                }),
                prod_q: 1,
                context: 1,
                length: 120,
                language: s("en"),
                data: vec![Data {
                    id: s("d1"),
                    name: s("provider"),
                    segment: vec![Segment {
                        id: s("s1"),
                        name: s("seg"),
                        value: s("v"),
                        ..Default::default()
                    }],
                    ..Default::default()
                }],
                ..Default::default()
            }),
            keywords: s("a,b"),
            ..Default::default()
        }),
        device: Some(Device {
            ua: s("Mozilla/5.0"),
            geo: Some(Geo {
                lat: 40.7,
                lon: -74.0,
                kind: 2,
                country: s("USA"),
                region: s("NY"),
                city: s("New York"),
                zip: s("10001"),
                utc_offset: -300,
                ..Default::default()
            }),
            lmt: 1,
            ip: s("192.0.2.1"),
            ipv6: s("2001:db8::1"),
            device_type: 4,
            make: s("Apple"),
            model: s("iPhone"),
            os: s("iOS"),
            osv: s("17.0"),
            h: 2532,
            w: 1170,
            px_ratio: 3.0,
            js: 1,
            language: s("en"),
            carrier: s("Carrier"),
            mccmnc: s("310-260"),
            connection_type: 2,
            ifa: s("ifa-1"),
            ..Default::default()
        }),
        user: Some(User {
            id: s("user-1"),
            buyer_uid: s("buyer-1"),
            yob: 1990,
            gender: s("O"),
            keywords: s("k"),
            geo: Some(Geo {
                country: s("USA"),
                ..Default::default()
            }),
            data: vec![Data {
                id: s("d2"),
                ..Default::default()
            }],
            ..Default::default()
        }),
        test: 1,
        at: 1,
        t_max: 120,
        w_seat: vec![s("seat-1")],
        b_seat: vec![s("seat-2")],
        all_imps: 1,
        cur: vec![s("USD")],
        w_lang: vec![s("en")],
        b_cat: vec![s("IAB25")],
        b_adv: vec![s("blocked.example.com")],
        b_app: vec![s("com.blocked.app")],
        source: Some(Source {
            fd: 1,
            tid: s("tid-1"),
            pchain: s("chain"),
            ..Default::default()
        }),
        regs: Some(Regs {
            coppa: 1,
            ..Default::default()
        }),
        ..Default::default()
    }
}

#[test]
fn bid_request_round_trip() {
    let input = full_bid_request();
    input.validate().expect("full request should be valid");

    let body = serde_json::to_string(&input).unwrap();
    let output: BidRequest = serde_json::from_str(&body).unwrap();
    assert_eq!(input, output);
}

/// Checks a sample of wire-format keys that are easy to get wrong against the
/// OpenRTB 2.5 specification.
#[test]
fn bid_request_json_keys() {
    let v = serde_json::to_value(full_bid_request()).unwrap();

    let checks = [
        "/site/content/prodq",
        "/site/content/len",
        "/site/ref",
        "/imp/0/pmp/private_auction",
        "/imp/0/pmp/deals/0/wadomain",
        "/imp/0/banner/expdir",
        "/imp/0/video/playbackmethod",
        "/imp/0/displaymanagerver",
        "/device/mccmnc",
        "/device/geo/utcoffset",
        "/device/geo/type",
        "/user/buyeruid",
        "/source/pchain",
        "/regs/coppa",
        "/imp/0/native/request",
        "/site/content/data/0/segment",
        "/imp/0/metric/0/vendor",
        "/imp/0/metric/0/type",
        "/imp/0/banner/format/0/w",
        "/imp/0/video/companionad/0/w",
        "/tmax",
    ];
    for path in checks {
        assert!(v.pointer(path).is_some(), "expected key {path} in JSON");
    }

    // Ratio-only formats must not emit zero w/h.
    let ratio = v.pointer("/imp/0/banner/format/1").unwrap();
    assert!(
        ratio.get("w").is_none(),
        "ratio format should omit w: {ratio}"
    );
    assert!(
        ratio.get("h").is_none(),
        "ratio format should omit h: {ratio}"
    );

    // Unset optionals and ext are omitted entirely.
    assert!(v.get("ext").is_none());
    assert!(v.get("app").is_none());
}

#[test]
fn bid_response_round_trip() {
    let input = BidResponse {
        id: s("resp-1"),
        bid_id: s("bid-batch-1"),
        cur: s("USD"),
        seat_bids: vec![SeatBid {
            seat: s("seat-1"),
            bids: vec![Bid {
                id: s("bid-1"),
                imp_id: s("imp-1"),
                price: 2.5,
                nurl: s("https://win.example.com"),
                burl: s("https://bill.example.com"),
                lurl: s("https://loss.example.com"),
                adm: s("<div></div>"),
                ad_id: s("ad-1"),
                adomain: vec![s("advertiser.com")],
                bundle: s("com.example.app"),
                iurl: s("https://img.example.com"),
                cid: s("campaign-1"),
                crid: s("creative-1"),
                tactic: s("t"),
                cat: vec![s("IAB1")],
                attr: vec![1],
                api: 3,
                protocol: 2,
                qag_media_rating: 1,
                language: s("en"),
                deal_id: s("deal-1"),
                w: 300,
                h: 250,
                exp: 300,
                ..Default::default()
            }],
            ..Default::default()
        }],
        ..Default::default()
    };
    input.validate().expect("full response should be valid");

    let body = serde_json::to_string(&input).unwrap();
    let output: BidResponse = serde_json::from_str(&body).unwrap();
    assert_eq!(input, output);

    let v: Value = serde_json::from_str(&body).unwrap();
    for path in [
        "/seatbid/0/bid/0/impid",
        "/seatbid/0/bid/0/adomain",
        "/bidid",
    ] {
        assert!(v.pointer(path).is_some(), "expected key {path} in JSON");
    }
}

#[test]
fn ext_round_trips_arbitrary_json() {
    let body = r#"{"id":"r","imp":[{"id":"i","banner":{"w":1,"h":1}}],"site":{},"regs":{"ext":{"gdpr":1}},"user":{"ext":{"consent":"abc"}}}"#;
    let req: BidRequest = serde_json::from_str(body).unwrap();
    assert_eq!(req.regs.as_ref().unwrap().ext.as_ref().unwrap()["gdpr"], 1);
    assert_eq!(
        req.user.as_ref().unwrap().ext.as_ref().unwrap()["consent"],
        "abc"
    );
    req.validate().unwrap();
}

#[test]
fn nested_errors_unwrap() {
    let req = BidRequest {
        id: s("req-1"),
        imp: vec![Imp {
            id: s("imp-1"),
            banner: Some(Banner::default()),
            ..Default::default()
        }],
        site: Some(Site::default()),
        ..Default::default()
    };
    let err = req.validate().unwrap_err();
    assert_eq!(err.root_cause(), &Error::InvalidBannerDimensions);
    assert_eq!(
        err.to_string(),
        "invalid impression: invalid banner: banner must have either w/h or format specified"
    );

    // The std::error::Error source chain mirrors the context wrappers.
    let mut depth = 0;
    let mut cur: &dyn std::error::Error = &err;
    while let Some(next) = cur.source() {
        cur = next;
        depth += 1;
    }
    assert_eq!(depth, 2);
}
