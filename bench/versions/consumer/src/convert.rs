// Shared by the native and wasm consumers: `convert(y, m, d)` returns the
// lunar date packed as year<<16 | leap<<15 | month<<8 | day, or 0 on error.
#[allow(unused_macros)]
macro_rules! ll {
    ($k:ident) => {
        #[inline(never)]
        pub fn convert(year: i32, month: u8, day: u8) -> u64 {
            match $k::solar_to_lunar($k::SolarDate { year, month, day }) {
                Ok(l) => ((l.year as u64) << 16) | ((l.is_leap_month as u64) << 15) | ((l.month as u64) << 8) | l.day as u64,
                Err(_) => 0,
            }
        }
    };
}
#[cfg(feature = "v0_1_0")] ll!(ll_0_1_0);
#[cfg(feature = "v0_2_0")] ll!(ll_0_2_0);
#[cfg(feature = "v0_3_0")] ll!(ll_0_3_0);
#[cfg(feature = "v0_3_1")] ll!(ll_0_3_1);
#[cfg(feature = "v0_3_2")] ll!(ll_0_3_2);
#[cfg(feature = "v0_3_3")] ll!(ll_0_3_3);
#[cfg(feature = "v1_0_0")] ll!(ll_1_0_0);
#[cfg(feature = "v1_1_0")] ll!(ll_1_1_0);
#[cfg(feature = "v1_2_0")] ll!(ll_1_2_0);
#[cfg(feature = "v1_2_1")] ll!(ll_1_2_1);
#[cfg(feature = "v1_3_0")] ll!(ll_1_3_0);
#[cfg(feature = "v1_4_0")] ll!(ll_1_4_0);
#[cfg(feature = "v1_4_0_table")] ll!(ll_1_4_0_table);

#[cfg(feature = "tyme")]
#[inline(never)]
pub fn convert(year: i32, month: u8, day: u8) -> u64 {
    use tyme4rs::tyme::solar::SolarDay;
    let d = SolarDay::from_ymd(year as isize, month as usize, day as usize).get_lunar_day();
    let m = d.get_lunar_month();
    ((m.get_year() as u64) << 16) | ((m.is_leap() as u64) << 15) | ((m.get_month() as u64) << 8) | d.get_day() as u64
}

// Baseline: same signature and I/O, no calendar.
#[cfg(feature = "none")]
#[inline(never)]
pub fn convert(year: i32, month: u8, day: u8) -> u64 {
    ((year as u64) << 16) | ((month as u64) << 8) | day as u64
}
