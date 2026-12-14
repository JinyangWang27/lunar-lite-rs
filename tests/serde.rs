#![cfg(feature = "serde")]

use lunar_lite::{LunarDate, SolarDate, StemBranch};

#[test]
fn solar_date_round_trips_through_json() {
    let date = SolarDate {
        year: 2024,
        month: 2,
        day: 10,
    };

    let json = serde_json::to_string(&date).unwrap();
    let back: SolarDate = serde_json::from_str(&json).unwrap();

    assert_eq!(date, back);
}

#[test]
fn lunar_date_round_trips_through_json() {
    let date = LunarDate {
        year: 2023,
        month: 2,
        day: 1,
        is_leap_month: true,
    };

    let json = serde_json::to_string(&date).unwrap();
    let back: LunarDate = serde_json::from_str(&json).unwrap();

    assert_eq!(date, back);
}

#[test]
fn serde_rejects_invalid_stem_branch_pair() {
    let json = r#"{"stem":"jia","branch":"chou"}"#;
    let err = serde_json::from_str::<StemBranch>(json).unwrap_err();
    assert!(err.to_string().contains("Invalid stem-branch pair"));
}

#[test]
fn solar_term_round_trips_as_snake_case() {
    let json = serde_json::to_string(&lunar_lite::SolarTerm::QingMing).unwrap();
    assert_eq!(json, "\"qing_ming\"");
    let back: lunar_lite::SolarTerm = serde_json::from_str(&json).unwrap();
    assert_eq!(back, lunar_lite::SolarTerm::QingMing);
}

#[test]
fn parsed_lunar_date_round_trips_through_json() {
    for text in ["甲辰年闰四月初一", "2025年八月十五", "腊月廿三"] {
        let parsed: lunar_lite::ParsedLunarDate = text.parse().unwrap();
        let json = serde_json::to_string(&parsed).unwrap();
        let back: lunar_lite::ParsedLunarDate = serde_json::from_str(&json).unwrap();
        assert_eq!(parsed, back, "{json}");
    }
    let parsed: lunar_lite::ParsedLunarDate = "2025年八月十五".parse().unwrap();
    assert_eq!(
        serde_json::to_string(&parsed).unwrap(),
        r#"{"year":{"number":2025},"month":8,"day":15,"is_leap_month":false}"#
    );
}
