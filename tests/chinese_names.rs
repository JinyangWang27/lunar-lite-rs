//! Chinese names, checked against tables written out independently of the
//! crate (the same names tyme4rs 1.5.0 uses).

mod common;

use lunar_lite::{LunarDate, SolarDate, StemBranch, lunar_year_stem_branch, solar_to_lunar};

const STEMS: [&str; 10] = ["甲", "乙", "丙", "丁", "戊", "己", "庚", "辛", "壬", "癸"];
const BRANCHES: [&str; 12] = [
    "子", "丑", "寅", "卯", "辰", "巳", "午", "未", "申", "酉", "戌", "亥",
];
const MONTHS: [&str; 12] = [
    "正月",
    "二月",
    "三月",
    "四月",
    "五月",
    "六月",
    "七月",
    "八月",
    "九月",
    "十月",
    "十一月",
    "十二月",
];
const DAYS: [&str; 30] = [
    "初一", "初二", "初三", "初四", "初五", "初六", "初七", "初八", "初九", "初十", "十一", "十二",
    "十三", "十四", "十五", "十六", "十七", "十八", "十九", "二十", "廿一", "廿二", "廿三", "廿四",
    "廿五", "廿六", "廿七", "廿八", "廿九", "三十",
];

fn sexagenary(index: usize) -> String {
    format!("{}{}", STEMS[index % 10], BRANCHES[index % 12])
}

#[test]
fn full_dates_match_the_name_tables() {
    // Every day of lunar years 1901..=2100.
    let first = SolarDate {
        year: 1901,
        month: 2,
        day: 19,
    };
    let last = SolarDate {
        year: 2101,
        month: 1,
        day: 28,
    };
    for solar in common::days(first, last) {
        let lunar = solar_to_lunar(solar).unwrap();
        let month = format!(
            "{}{}",
            if lunar.is_leap_month { "闰" } else { "" },
            MONTHS[lunar.month as usize - 1]
        );
        let day = DAYS[lunar.day as usize - 1];
        // 1984 was 甲子.
        let year = sexagenary((lunar.year - 1984).rem_euclid(60) as usize);
        assert_eq!(lunar_year_stem_branch(lunar.year).to_string(), year);
        assert_eq!(
            lunar.to_chinese_string(),
            format!("{year}年{month}{day}"),
            "{solar:?}"
        );
        assert_eq!(lunar.chinese_day_name(), day);
        assert_eq!(lunar.chinese_month_name(), month);
    }
}

#[test]
fn stem_branch_display_matches_the_sixty_cycle() {
    for index in 0..60 {
        assert_eq!(
            StemBranch::from_cycle_index(index).to_string(),
            sexagenary(index)
        );
    }
}

#[test]
fn leap_month_name() {
    let date = LunarDate {
        year: 2023,
        month: 2,
        day: 1,
        is_leap_month: true,
    };
    assert_eq!(date.chinese_month_name(), "闰二月");
    assert_eq!(date.to_chinese_string(), "癸卯年闰二月初一");
}
