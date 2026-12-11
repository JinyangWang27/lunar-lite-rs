//! Prints the workload definitions (range, sizes, samples) for the report.
use lunar_lite_version_bench as h;

fn main() {
    let (lo, hi) = h::common_solar_range();
    println!("common_solar_range,{lo},{hi},{}", h::common_solar_days().len());
    println!("repeated_solar,{}", h::REPEATED_SOLAR);
    println!("repeated_lunar,{}", h::repeated_lunar());
    let (rs, rl, bs, bl) = (h::random_solar(), h::random_lunar(), h::boundary_solar(), h::boundary_lunar());
    println!("random_solar,{},first={},last={}", rs.len(), rs[0], rs[rs.len() - 1]);
    println!("random_lunar,{},first={},leap_share={:.4}", rl.len(), rl[0], rl.iter().filter(|l| l.leap).count() as f64 / rl.len() as f64);
    println!("boundary_solar,{}", bs.len());
    println!("boundary_lunar,{},leap={}", bl.len(), bl.iter().filter(|l| l.leap).count());
}
