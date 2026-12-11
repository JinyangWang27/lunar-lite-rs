//! `month_starts <backend>`: prints `lunar_year,month,leap,first_solar_day` for
//! every lunar month that starts inside the common range, per that backend.
use lunar_lite_version_bench::{self as h};

fn main() {
    let e = h::find(&std::env::args().nth(1).expect("backend")).expect("unknown backend");
    println!("lunar_year,month,leap,start");
    for d in h::common_solar_days() {
        if let Some(l) = (e.s2l)(d) {
            if l.day == 1 {
                println!("{},{},{},{d}", l.year, l.month, l.leap as u8);
            }
        }
    }
}
