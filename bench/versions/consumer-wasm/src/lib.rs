//! WASM footprint probe: exports `lunar_convert(y, m, d) -> u64`.
#[path = "../../consumer/src/convert.rs"]
mod convert;

#[unsafe(no_mangle)]
pub extern "C" fn lunar_convert(year: i32, month: u32, day: u32) -> u64 {
    convert::convert(year, month as u8, day as u8)
}
