//! `consumer YYYY MM DD` → prints the packed lunar date. Footprint probe only.
#[path = "convert.rs"]
mod convert;

fn main() {
    let a: Vec<i64> = std::env::args().skip(1).filter_map(|s| s.parse().ok()).collect();
    let (y, m, d) = match a.as_slice() {
        [y, m, d] => (*y as i32, *m as u8, *d as u8),
        _ => (2026, 12, 11),
    };
    println!("{}", convert::convert(y, m, d));
}
