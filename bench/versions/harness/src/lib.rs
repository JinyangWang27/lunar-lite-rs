//! Shared plumbing for the cross-version lunar-lite benchmarks.
//!
//! Every published lunar-lite release (plus `tyme4rs` as an external
//! baseline) is wrapped behind one [`Backend`] trait with harness-local date
//! types, so every version runs the identical workload through the identical
//! call shape. Workloads are deterministic (fixed seed) and restricted to
//! inputs that every backend accepts, so no version is timed on an error path.

use std::panic::{self, AssertUnwindSafe};
use std::sync::OnceLock;

/// A Gregorian/Julian solar date, independent of any lunar-lite version.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Solar {
    pub year: i32,
    pub month: u8,
    pub day: u8,
}

/// A Chinese lunar date, independent of any lunar-lite version.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Lunar {
    pub year: i32,
    pub month: u8,
    pub day: u8,
    pub leap: bool,
}

impl std::fmt::Display for Solar {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{:04}-{:02}-{:02}", self.year, self.month, self.day)
    }
}

impl std::fmt::Display for Lunar {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let leap = if self.leap { "闰" } else { "" };
        write!(f, "{:04}-{}{:02}-{:02}", self.year, leap, self.month, self.day)
    }
}

/// One conversion implementation under test.
pub trait Backend {
    /// Version label, e.g. `"0.1.0"` or `"tyme4rs-1.5.0"`.
    const NAME: &'static str;
    /// Solar → lunar; `None` on any error.
    fn s2l(s: Solar) -> Option<Lunar>;
    /// Lunar → solar; `None` on any error.
    fn l2s(l: Lunar) -> Option<Solar>;
    /// Solar → lunar with the backend's own error rendered via `Debug`.
    fn s2l_detail(s: Solar) -> Result<Lunar, String>;
    /// Lunar → solar with the backend's own error rendered via `Debug`.
    fn l2s_detail(l: Lunar) -> Result<Solar, String>;
}

macro_rules! lunar_lite_backends {
    ($($ty:ident => $krate:ident, $ver:literal;)*) => {
        $(
            #[doc = concat!("lunar-lite ", $ver)]
            pub struct $ty;
            impl Backend for $ty {
                const NAME: &'static str = $ver;
                #[inline]
                fn s2l(s: Solar) -> Option<Lunar> {
                    $krate::solar_to_lunar($krate::SolarDate { year: s.year, month: s.month, day: s.day })
                        .ok()
                        .map(|l| Lunar { year: l.year, month: l.month, day: l.day, leap: l.is_leap_month })
                }
                #[inline]
                fn l2s(l: Lunar) -> Option<Solar> {
                    $krate::lunar_to_solar($krate::LunarDate {
                        year: l.year, month: l.month, day: l.day, is_leap_month: l.leap,
                    })
                    .ok()
                    .map(|s| Solar { year: s.year, month: s.month, day: s.day })
                }
                fn s2l_detail(s: Solar) -> Result<Lunar, String> {
                    $krate::solar_to_lunar($krate::SolarDate { year: s.year, month: s.month, day: s.day })
                        .map(|l| Lunar { year: l.year, month: l.month, day: l.day, leap: l.is_leap_month })
                        .map_err(|e| format!("{e:?}"))
                }
                fn l2s_detail(l: Lunar) -> Result<Solar, String> {
                    $krate::lunar_to_solar($krate::LunarDate {
                        year: l.year, month: l.month, day: l.day, is_leap_month: l.leap,
                    })
                    .map(|s| Solar { year: s.year, month: s.month, day: s.day })
                    .map_err(|e| format!("{e:?}"))
                }
            }
        )*
    };
}

lunar_lite_backends! {
    V0_1_0 => ll_0_1_0, "0.1.0";
    V0_2_0 => ll_0_2_0, "0.2.0";
    V0_3_0 => ll_0_3_0, "0.3.0";
    V0_3_1 => ll_0_3_1, "0.3.1";
    V0_3_2 => ll_0_3_2, "0.3.2";
    V0_3_3 => ll_0_3_3, "0.3.3";
    V1_0_0 => ll_1_0_0, "1.0.0";
    V1_1_0 => ll_1_1_0, "1.1.0";
    V1_2_0 => ll_1_2_0, "1.2.0";
    V1_2_1 => ll_1_2_1, "1.2.1";
    V1_3_0 => ll_1_3_0, "1.3.0";
    V1_4_0 => ll_1_4_0, "1.4.0";
    V1_4_0Table => ll_1_4_0_table, "1.4.0-table";
}

/// `tyme4rs` 1.5.0, the upstream the 1.1.0+ backend was adapted from.
pub struct Tyme;

fn quiet<T>(f: impl FnOnce() -> T) -> Result<T, String> {
    // tyme4rs panics on invalid input; the detail variants turn that into Err.
    let prev = panic::take_hook();
    panic::set_hook(Box::new(|_| {}));
    let r = panic::catch_unwind(AssertUnwindSafe(f)).map_err(|p| {
        p.downcast_ref::<String>()
            .cloned()
            .or_else(|| p.downcast_ref::<&str>().map(|s| s.to_string()))
            .unwrap_or_else(|| "panic".into())
    });
    panic::set_hook(prev);
    r.map_err(|m| format!("panic: {m}"))
}

impl Backend for Tyme {
    const NAME: &'static str = "tyme4rs-1.5.0";
    #[inline]
    fn s2l(s: Solar) -> Option<Lunar> {
        let d = tyme4rs::tyme::solar::SolarDay::from_ymd(s.year as isize, s.month as usize, s.day as usize)
            .get_lunar_day();
        let m = d.get_lunar_month();
        Some(Lunar { year: m.get_year() as i32, month: m.get_month() as u8, day: d.get_day() as u8, leap: m.is_leap() })
    }
    #[inline]
    fn l2s(l: Lunar) -> Option<Solar> {
        let month = if l.leap { -(l.month as isize) } else { l.month as isize };
        let s = tyme4rs::tyme::lunar::LunarDay::from_ymd(l.year as isize, month, l.day as usize).get_solar_day();
        Some(Solar { year: s.get_year() as i32, month: s.get_month() as u8, day: s.get_day() as u8 })
    }
    fn s2l_detail(s: Solar) -> Result<Lunar, String> {
        quiet(|| Self::s2l(s)).map(|o| o.unwrap())
    }
    fn l2s_detail(l: Lunar) -> Result<Solar, String> {
        quiet(|| Self::l2s(l)).map(|o| o.unwrap())
    }
}

/// Function-pointer view of a backend, for tools that iterate at runtime.
#[derive(Clone, Copy)]
pub struct Entry {
    pub name: &'static str,
    pub s2l: fn(Solar) -> Option<Lunar>,
    pub l2s: fn(Lunar) -> Option<Solar>,
    pub s2l_detail: fn(Solar) -> Result<Lunar, String>,
    pub l2s_detail: fn(Lunar) -> Result<Solar, String>,
}

const fn entry<B: Backend>() -> Entry {
    Entry { name: B::NAME, s2l: B::s2l, l2s: B::l2s, s2l_detail: B::s2l_detail, l2s_detail: B::l2s_detail }
}

/// Every backend, oldest lunar-lite first, tyme4rs last.
pub const ENTRIES: &[Entry] = &[
    entry::<V0_1_0>(),
    entry::<V0_2_0>(),
    entry::<V0_3_0>(),
    entry::<V0_3_1>(),
    entry::<V0_3_2>(),
    entry::<V0_3_3>(),
    entry::<V1_0_0>(),
    entry::<V1_1_0>(),
    entry::<V1_2_0>(),
    entry::<V1_2_1>(),
    entry::<V1_3_0>(),
    entry::<V1_4_0>(),
    entry::<V1_4_0Table>(),
    entry::<Tyme>(),
];

/// Looks a backend up by name (`"1.3.0"`, `"tyme4rs-1.5.0"`, or `"tyme"`).
pub fn find(name: &str) -> Option<Entry> {
    ENTRIES.iter().copied().find(|e| e.name == name || (name == "tyme" && e.name.starts_with("tyme")))
}

/// Calls `$m!(Type)` once per backend type, for statically dispatched code.
#[macro_export]
macro_rules! for_each_backend {
    ($m:ident) => {
        $m!($crate::V0_1_0);
        $m!($crate::V0_2_0);
        $m!($crate::V0_3_0);
        $m!($crate::V0_3_1);
        $m!($crate::V0_3_2);
        $m!($crate::V0_3_3);
        $m!($crate::V1_0_0);
        $m!($crate::V1_1_0);
        $m!($crate::V1_2_0);
        $m!($crate::V1_2_1);
        $m!($crate::V1_3_0);
        $m!($crate::V1_4_0);
        $m!($crate::V1_4_0Table);
        $m!($crate::Tyme);
    };
}

// ---------------------------------------------------------------- calendar

/// Days since 1970-01-01 in the proleptic Gregorian calendar (Hinnant).
pub fn days_from_civil(s: Solar) -> i64 {
    let (m, d) = (s.month as i64, s.day as i64);
    let y = s.year as i64 - if m <= 2 { 1 } else { 0 };
    let era = if y >= 0 { y } else { y - 399 } / 400;
    let yoe = y - era * 400;
    let mp = (m + 9) % 12;
    let doy = (153 * mp + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146_097 + doe - 719_468
}

/// Inverse of [`days_from_civil`].
pub fn civil_from_days(days: i64) -> Solar {
    let z = days + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = yoe + era * 400 + if m <= 2 { 1 } else { 0 };
    Solar { year: y as i32, month: m as u8, day: d as u8 }
}

// --------------------------------------------------------------- workloads

/// Deterministic SplitMix64, so every run and every backend sees the same inputs.
pub struct SplitMix64(pub u64);

impl SplitMix64 {
    pub fn next_u64(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }
    pub fn below(&mut self, n: u64) -> u64 {
        self.next_u64() % n
    }
}

pub const SEED: u64 = 0x1u64 << 63 | 0x6c75_6e61_725f_6c74; // "lunar_lt"
pub const RANDOM_LEN: usize = 4096;

/// The date MSIME would convert in practice: "today" (fixed for reproducibility).
pub const REPEATED_SOLAR: Solar = Solar { year: 2026, month: 12, day: 11 };

/// Inclusive solar-day range every backend converts successfully, found by
/// scanning outward from 2000-01-01 with the narrowest (table) versions.
pub fn common_solar_range() -> (Solar, Solar) {
    static R: OnceLock<(Solar, Solar)> = OnceLock::new();
    *R.get_or_init(|| {
        let ok = |d: i64| ENTRIES.iter().all(|e| (e.s2l)(civil_from_days(d)).is_some());
        let mid = days_from_civil(Solar { year: 2000, month: 1, day: 1 });
        let (mut lo, mut hi) = (mid, mid);
        while ok(lo - 1) && lo > days_from_civil(Solar { year: 1800, month: 1, day: 1 }) {
            lo -= 1;
        }
        while ok(hi + 1) && hi < days_from_civil(Solar { year: 2200, month: 1, day: 1 }) {
            hi += 1;
        }
        (civil_from_days(lo), civil_from_days(hi))
    })
}

/// Every solar day of [`common_solar_range`].
pub fn common_solar_days() -> Vec<Solar> {
    let (lo, hi) = common_solar_range();
    (days_from_civil(lo)..=days_from_civil(hi)).map(civil_from_days).collect()
}

fn l2s_ok_everywhere(l: Lunar) -> bool {
    ENTRIES.iter().all(|e| (e.l2s)(l).is_some())
}

/// The lunar date of [`REPEATED_SOLAR`] (identical in every version).
pub fn repeated_lunar() -> Lunar {
    V1_3_0::s2l(REPEATED_SOLAR).unwrap()
}

/// [`RANDOM_LEN`] uniformly random solar days of the common range.
pub fn random_solar() -> Vec<Solar> {
    let (lo, hi) = common_solar_range();
    let (lo, hi) = (days_from_civil(lo), days_from_civil(hi));
    let mut rng = SplitMix64(SEED);
    (0..RANDOM_LEN).map(|_| civil_from_days(lo + rng.below((hi - lo + 1) as u64) as i64)).collect()
}

/// [`RANDOM_LEN`] random lunar dates: random common-range solar days mapped
/// through tyme4rs, keeping only those every backend can convert back.
pub fn random_lunar() -> Vec<Lunar> {
    let (lo, hi) = common_solar_range();
    let (lo, hi) = (days_from_civil(lo), days_from_civil(hi));
    let mut rng = SplitMix64(SEED ^ 0xA5A5);
    let mut out = Vec::with_capacity(RANDOM_LEN);
    while out.len() < RANDOM_LEN {
        let l = Tyme::s2l(civil_from_days(lo + rng.below((hi - lo + 1) as u64) as i64)).unwrap();
        if l2s_ok_everywhere(l) {
            out.push(l);
        }
    }
    out
}

/// Solar days at calendar-policy edges: the first and last day of every leap
/// month and of the months on either side of it, lunar New Year's Eve/Day,
/// and solar year-end / Feb 28-29 / Mar 1, across the common range (as the
/// tyme4rs reference sees them). Sorted, deduplicated.
pub fn boundary_solar() -> Vec<Solar> {
    let days = common_solar_days();
    let lunar: Vec<Lunar> = days.iter().map(|&d| Tyme::s2l(d).unwrap()).collect();
    // Month spans as (first index, last index, is leap), in order.
    let mut months: Vec<(usize, usize, bool)> = Vec::new();
    for (i, l) in lunar.iter().enumerate() {
        match months.last_mut() {
            Some(m) if l.day != 1 => m.1 = i,
            _ => months.push((i, i, l.leap)),
        }
    }
    let mut picked = vec![false; days.len()];
    for k in 0..months.len() {
        let near_leap = months[k].2
            || k.checked_sub(1).is_some_and(|p| months[p].2)
            || months.get(k + 1).is_some_and(|n| n.2);
        let (first, last) = (months[k].0, months[k].1);
        // A partial month at either end of the range has no real first/last day.
        let complete = lunar[first].day == 1 && last + 1 < days.len();
        if near_leap && complete {
            picked[first] = true;
            picked[last] = true;
        }
        let l = lunar[first];
        if l.month == 1 && l.day == 1 && !l.leap {
            picked[first] = true;
            if first > 0 {
                picked[first - 1] = true;
            }
        }
    }
    for (i, s) in days.iter().enumerate() {
        if (s.month == 12 && s.day == 31) || (s.month == 1 && s.day == 1) || (s.month == 2 && s.day >= 28) || (s.month == 3 && s.day == 1) {
            picked[i] = true;
        }
    }
    days.iter().zip(picked).filter_map(|(&d, p)| p.then_some(d)).collect()
}

/// The lunar side of [`boundary_solar`], filtered to dates every backend accepts.
pub fn boundary_lunar() -> Vec<Lunar> {
    let mut v: Vec<Lunar> = boundary_solar().into_iter().map(|s| Tyme::s2l(s).unwrap()).filter(|&l| l2s_ok_everywhere(l)).collect();
    v.dedup();
    v
}
