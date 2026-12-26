//! Build-time generator for the compiled-in calendar data.
//!
//! Reads the reviewable source data under `data/astronomical/` and
//! `data/lunar_table/` and emits two Rust files into `$OUT_DIR`
//! (`astronomical_data.rs` and `lunar_table.rs`) containing typed constants.
//! The runtime crate `include!`s them, so there is no file I/O or parsing at
//! runtime.
//!
//! Portions of the source data are adapted from MIT-licensed `6tail/tyme4rs`;
//! see `LICENSE-THIRD-PARTY.md`. Float values are parsed and re-emitted with
//! `{:?}` (shortest round-tripping form), so no numerical value changes.

use std::env;
use std::fmt::Write as _;
use std::fs;
use std::path::{Path, PathBuf};

// Lunar-year bounds; kept in sync with `src/astronomical/lunar_year.rs`.
const MIN_LUNAR_YEAR: i64 = -1;
const MAX_LUNAR_YEAR: i64 = 9_999;

// Lunar-table bounds; kept in sync with `data/lunar_table/`.
const TABLE_FIRST_YEAR: i64 = 1;
const TABLE_LAST_YEAR: i64 = 2150;

// Lunar years of the calendar at UTC+9 (`data/lunar_table/utc9_years.txt`).
const UTC9_FIRST_YEAR: i64 = 1912;
const UTC9_LAST_YEAR: i64 = 2100;

fn data_path(name: &str) -> PathBuf {
    let manifest = env::var("CARGO_MANIFEST_DIR").expect("CARGO_MANIFEST_DIR");
    let dir = if name.starts_with("lunar_table/") {
        "data"
    } else {
        "data/astronomical"
    };
    Path::new(&manifest).join(dir).join(name)
}

fn read(name: &str) -> String {
    let path = data_path(name);
    fs::read_to_string(&path).unwrap_or_else(|e| panic!("reading {}: {e}", path.display()))
}

/// Parses every comma- or whitespace-separated numeric field in a file,
/// flattening rows in order. `#` starts a comment; blank lines are skipped.
fn parse_floats_csv(name: &str) -> Vec<f64> {
    let text = read(name);
    let mut out = Vec::new();
    for (lineno, raw) in text.lines().enumerate() {
        let line = raw.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        for field in line.split(',') {
            let field = field.trim();
            if field.is_empty() {
                continue;
            }
            let value = field
                .parse::<f64>()
                .unwrap_or_else(|_| panic!("{name}:{}: invalid f64 field {field:?}", lineno + 1));
            out.push(value);
        }
    }
    out
}

/// Parses a sectioned coefficient file into `(section_name, values)` pairs in
/// file order. `[name]` opens a section; `#` starts a comment.
fn parse_sections(name: &str) -> Vec<(String, Vec<f64>)> {
    let text = read(name);
    let mut sections: Vec<(String, Vec<f64>)> = Vec::new();
    for (lineno, raw) in text.lines().enumerate() {
        let line = raw.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        if let Some(inner) = line.strip_prefix('[').and_then(|s| s.strip_suffix(']')) {
            sections.push((inner.to_string(), Vec::new()));
            continue;
        }
        let value = line
            .parse::<f64>()
            .unwrap_or_else(|_| panic!("{name}:{}: invalid f64 {line:?}", lineno + 1));
        let current = sections
            .last_mut()
            .unwrap_or_else(|| panic!("{name}:{}: value before any [section]", lineno + 1));
        current.1.push(value);
    }
    sections
}

/// Reads a single encoded/text payload line (skipping `#` comments).
fn read_payload_line(name: &str) -> String {
    let text = read(name);
    let mut payload = String::new();
    for raw in text.lines() {
        let line = raw.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        payload.push_str(line);
    }
    assert!(!payload.is_empty(), "{name}: payload is empty");
    payload
}

/// Expands the compressed correction encoding into a digit string. This runs at
/// build time only; the decoded string is emitted as a `static`.
fn decode(os: &str) -> String {
    let mut s = os.replace('J', "00");
    s = s.replace('I', "000");
    s = s.replace('H', "0000");
    s = s.replace('G', "00000");
    s = s.replace('t', "02");
    s = s.replace('s', "002");
    s = s.replace('r', "0002");
    s = s.replace('q', "00002");
    s = s.replace('p', "000002");
    s = s.replace('o', "0000002");
    s = s.replace('n', "00000002");
    s = s.replace('m', "000000002");
    s = s.replace('l', "0000000002");
    s = s.replace('k', "01");
    s = s.replace('j', "0101");
    s = s.replace('i', "001");
    s = s.replace('h', "001001");
    s = s.replace('g', "0001");
    s = s.replace('f', "00001");
    s = s.replace('e', "000001");
    s = s.replace('d', "0000001");
    s = s.replace('c', "00000001");
    s = s.replace('b', "000000001");
    s = s.replace('a', "0000000001");
    s = s.replace(
        'A',
        "000000000000000000000000000000000000000000000000000000000000",
    );
    s = s.replace('B', "00000000000000000000000000000000000000000000000000");
    s = s.replace('C', "0000000000000000000000000000000000000000");
    s = s.replace('D', "000000000000000000000000000000");
    s = s.replace('E', "00000000000000000000");
    s = s.replace('F', "0000000000");
    s
}

fn assert_correction_digits(name: &str, value: &str) {
    assert!(
        value.bytes().all(|b| matches!(b, b'0'..=b'2')),
        "{name}: decoded corrections must contain only 0, 1, or 2"
    );
}

fn emit_f64_array(out: &mut String, name: &str, values: &[f64]) {
    writeln!(out, "pub(crate) static {name}: [f64; {}] = [", values.len()).unwrap();
    for v in values {
        writeln!(out, "    {v:?},").unwrap();
    }
    out.push_str("];\n\n");
}

fn emit_nested_f64(out: &mut String, name: &str, sections: &[(String, Vec<f64>)]) {
    writeln!(out, "pub(crate) static {name}: &[&[f64]] = &[").unwrap();
    for (_, values) in sections {
        out.push_str("    &[\n");
        for v in values {
            writeln!(out, "        {v:?},").unwrap();
        }
        out.push_str("    ],\n");
    }
    out.push_str("];\n\n");
}

fn emit_str(out: &mut String, name: &str, value: &str) {
    // The decoded correction strings and leap-month codes are plain ASCII
    // digits/letters, so a raw string literal is safe and exact.
    writeln!(out, "pub(crate) static {name}: &str = r\"{value}\";\n").unwrap();
}

fn main() {
    println!("cargo:rerun-if-changed=data/lunar_table/historical_years.txt");
    println!("cargo:rerun-if-changed=data/lunar_table/lunar_years.txt");
    println!("cargo:rerun-if-changed=data/lunar_table/utc9_years.txt");
    println!("cargo:rerun-if-changed=build.rs");
    write_out("lunar_table.rs", &lunar_table());

    // The astronomical kernel's data is only compiled in with its feature, so a
    // table-only build neither reads nor tracks those inputs.
    if env::var_os("CARGO_FEATURE_ASTRONOMICAL").is_some() {
        astronomical_data();
    }
}

/// Generates `$OUT_DIR/astronomical_data.rs` from `data/astronomical/`.
fn astronomical_data() {
    for file in [
        "delta_t.csv",
        "nutation_terms.csv",
        "earth_longitude_terms.txt",
        "moon_longitude_terms.txt",
        "qi_calibration.csv",
        "shuo_calibration.csv",
        "qi_corrections.txt",
        "shuo_corrections.txt",
        "leap_month_codes.txt",
    ] {
        println!("cargo:rerun-if-changed=data/astronomical/{file}");
    }

    let nutation = parse_floats_csv("nutation_terms.csv");
    assert!(
        !nutation.is_empty() && nutation.len() % 5 == 0,
        "nutation_terms.csv: expected a multiple of 5 fields, got {}",
        nutation.len()
    );

    let delta_t = parse_floats_csv("delta_t.csv");
    assert!(
        delta_t.len() >= 7,
        "delta_t.csv: too few fields ({})",
        delta_t.len()
    );

    let earth_sections = parse_sections("earth_longitude_terms.txt");
    assert_eq!(
        earth_sections.len(),
        1,
        "earth_longitude_terms.txt: expected exactly one section"
    );
    let earth = &earth_sections[0].1;
    assert!(!earth.is_empty(), "earth_longitude_terms.txt: empty series");

    let moon_sections = parse_sections("moon_longitude_terms.txt");
    assert!(
        !moon_sections.is_empty(),
        "moon_longitude_terms.txt: no sections"
    );
    for (sec, values) in &moon_sections {
        assert!(
            !values.is_empty(),
            "moon_longitude_terms.txt: section [{sec}] is empty"
        );
        // kernel.rs::moon_ecliptic_longitude consumes coefficients in 6-value groups.
        assert!(
            values.len() % 6 == 0,
            "moon_longitude_terms.txt: section [{sec}] length must be a multiple of 6, got {}",
            values.len()
        );
    }

    let qi_cal = parse_floats_csv("qi_calibration.csv");
    assert!(
        qi_cal.len() >= 3 && qi_cal.len() % 2 == 1,
        "qi_calibration.csv: expected pairs plus a terminal (odd count), got {}",
        qi_cal.len()
    );

    let shuo_cal = parse_floats_csv("shuo_calibration.csv");
    assert!(
        shuo_cal.len() >= 3 && shuo_cal.len() % 2 == 1,
        "shuo_calibration.csv: expected pairs plus a terminal (odd count), got {}",
        shuo_cal.len()
    );

    let qi_corrections = decode(&read_payload_line("qi_corrections.txt"));
    assert!(
        !qi_corrections.is_empty(),
        "qi_corrections.txt: decoded to empty"
    );
    assert_correction_digits("qi_corrections.txt", &qi_corrections);

    let shuo_corrections = decode(&read_payload_line("shuo_corrections.txt"));
    assert!(
        !shuo_corrections.is_empty(),
        "shuo_corrections.txt: decoded to empty"
    );
    assert_correction_digits("shuo_corrections.txt", &shuo_corrections);

    let leap_codes = read_payload_line("leap_month_codes.txt");
    let expected_leap_len = (MAX_LUNAR_YEAR - MIN_LUNAR_YEAR + 1) as usize;
    assert_eq!(
        leap_codes.len(),
        expected_leap_len,
        "leap_month_codes.txt: expected {expected_leap_len} chars for years \
         {MIN_LUNAR_YEAR}..={MAX_LUNAR_YEAR}, got {}",
        leap_codes.len()
    );
    assert!(
        leap_codes
            .bytes()
            .all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'c')),
        "leap_month_codes.txt: invalid leap-month code"
    );

    let mut out = String::new();
    out.push_str("// @generated by build.rs from data/astronomical/*. Do not edit.\n\n");
    emit_f64_array(&mut out, "NUTATION_TERMS", &nutation);
    emit_f64_array(&mut out, "DELTA_T_TABLE", &delta_t);
    emit_f64_array(&mut out, "EARTH_LONGITUDE_TERMS", earth);
    emit_nested_f64(&mut out, "MOON_LONGITUDE_TERMS", &moon_sections);
    emit_f64_array(&mut out, "QI_CALIBRATION", &qi_cal);
    emit_f64_array(&mut out, "SHUO_CALIBRATION", &shuo_cal);
    emit_str(&mut out, "QI_CORRECTIONS", &qi_corrections);
    emit_str(&mut out, "SHUO_CORRECTIONS", &shuo_corrections);
    emit_str(&mut out, "LEAP_MONTH_CODES", &leap_codes);

    write_out("astronomical_data.rs", &out);
}

fn write_out(file: &str, contents: &str) {
    let out_dir = env::var("OUT_DIR").expect("OUT_DIR");
    let dest = Path::new(&out_dir).join(file);
    fs::write(&dest, contents).unwrap_or_else(|e| panic!("writing {}: {e}", dest.display()));
}

/// Days since 1970-01-01: Julian calendar before 1582-10-15, Gregorian from
/// then on. Must match `days_from_civil` in `src/table.rs`.
fn days_from_civil(year: i64, month: i64, day: i64) -> i64 {
    let y = if month <= 2 { year - 1 } else { year };
    let mp = (month + 9) % 12;
    let doy = (153 * mp + 2) / 5 + day - 1;
    if (year, month, day) < (1582, 10, 15) {
        // Years from 1 CE, so `y` is never negative.
        return 365 * y + y / 4 + doy - 719_470;
    }
    let era = y / 400;
    let yoe = y - era * 400;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146_097 + doe - 719_468
}

/// One row of a lunar-year file.
struct Row {
    /// Where it is, for error messages.
    at: String,
    year: i64,
    /// First day of the year, and of the next one (days since 1970-01-01).
    start: i64,
    end: i64,
    word: u32,
}

/// Reads a lunar-year file under `data/lunar_table/`, checks the shape of each
/// row and packs it into a `u32`:
///
/// - bits `0..=12`: bit `i` set means the `i`-th month of the year (calendar
///   order, the leap month directly after its regular month) has 30 days,
///   clear means 29;
/// - bits `13..=16`: the leap month number, `0` for none;
/// - bits `17..=22`: lunar New Year's Day as a 0-based day of the year it
///   falls in (always January or February; Julian calendar before 1582-10-15);
/// - bit `23`: the last month has 28 days (its bit `i` is then clear). Only
///   lunar year 236 has one, from 景初's calendar reform.
fn lunar_years(name: &str) -> Vec<Row> {
    let mut rows = Vec::new();
    for (lineno, raw) in read(name).lines().enumerate() {
        let line = raw.split('#').next().unwrap_or("").trim();
        if line.is_empty() {
            continue;
        }
        let at = format!("{name}:{}", lineno + 1);
        let fields: Vec<&str> = line.split_whitespace().collect();
        assert!(
            fields.len() == 15 || fields.len() == 16,
            "{at}: expected 15 or 16 fields"
        );
        let year: i64 = fields[0]
            .parse()
            .unwrap_or_else(|_| panic!("{at}: bad year"));

        let (month, day) = fields[1]
            .split_once('-')
            .and_then(|(m, d)| Some((m.parse::<i64>().ok()?, d.parse::<i64>().ok()?)))
            .unwrap_or_else(|| panic!("{at}: new year must be MM-DD"));
        assert!(
            month == 1 || month == 2,
            "{at}: new year must fall in Jan or Feb"
        );
        let start = days_from_civil(year, month, day);
        let day_of_year = start - days_from_civil(year, 1, 1);
        assert!(
            (0..64).contains(&day_of_year),
            "{at}: new-year offset overflows 6 bits"
        );

        let leap: i64 = fields[2]
            .parse()
            .unwrap_or_else(|_| panic!("{at}: bad leap month"));
        assert!((0..=12).contains(&leap), "{at}: leap month must be 0..=12");
        let lengths = &fields[3..];
        let expected_months = if leap == 0 { 12 } else { 13 };
        assert_eq!(
            lengths.len(),
            expected_months,
            "{at}: month count does not match leap month"
        );

        let mut word = (leap as u32) << 13 | (day_of_year as u32) << 17;
        let mut total = 0;
        for (index, length) in lengths.iter().enumerate() {
            match *length {
                "29" => total += 29,
                "30" => {
                    total += 30;
                    word |= 1 << index;
                }
                "28" if year == 236 && index == lengths.len() - 1 => {
                    total += 28;
                    word |= 1 << 23;
                }
                other => panic!("{at}: month length must be 29 or 30, got {other:?}"),
            }
        }
        rows.push(Row {
            at,
            year,
            start,
            end: start + total,
            word,
        });
    }
    rows
}

/// Checks that every year follows the previous one and starts exactly where
/// its months end.
fn assert_continuous<'a>(rows: impl IntoIterator<Item = &'a Row>) {
    let mut rows = rows.into_iter();
    let mut previous = rows.next().expect("at least one row");
    for row in rows {
        assert_eq!(
            row.year,
            previous.year + 1,
            "{}: years must be consecutive",
            row.at
        );
        assert_eq!(
            row.start, previous.end,
            "{}: new year does not follow the last month of {}",
            row.at, previous.at
        );
        previous = row;
    }
}

/// Generates `$OUT_DIR/lunar_table.rs`: one `u32` per lunar year (see
/// [`lunar_years`]) from `historical_years.txt` (lunar years `1..=1911`) and
/// `lunar_years.txt` (`1912..=2150`), and those of the calendar at UTC+9 from
/// `utc9_years.txt`.
fn lunar_table() -> String {
    let mut table = lunar_years("lunar_table/historical_years.txt");
    table.extend(lunar_years("lunar_table/lunar_years.txt"));
    assert_continuous(&table);
    assert_eq!(
        (table[0].year, table[table.len() - 1].year),
        (TABLE_FIRST_YEAR, TABLE_LAST_YEAR),
        "the table must cover {TABLE_FIRST_YEAR}..={TABLE_LAST_YEAR}"
    );

    let mut out = String::new();
    out.push_str("// @generated by build.rs from data/lunar_table/. Do not edit.\n\n");
    for (name, value) in [
        ("TABLE_FIRST_YEAR", TABLE_FIRST_YEAR),
        ("TABLE_LAST_YEAR", TABLE_LAST_YEAR),
        ("UTC9_FIRST_YEAR", UTC9_FIRST_YEAR),
        ("UTC9_LAST_YEAR", UTC9_LAST_YEAR),
    ] {
        writeln!(out, "pub(crate) const {name}: i32 = {value};").unwrap();
    }
    emit_words(&mut out, "LUNAR_YEARS", table.iter().map(|row| row.word));

    // The calendar at UTC+9 is the Chinese one in the years its file leaves out.
    let own = lunar_years("lunar_table/utc9_years.txt");
    let chinese = |year: i64| &table[(year - TABLE_FIRST_YEAR) as usize];
    let mut utc9: Vec<&Row> = (UTC9_FIRST_YEAR..=UTC9_LAST_YEAR).map(chinese).collect();
    let mut previous = UTC9_FIRST_YEAR - 1;
    for row in &own {
        assert!(
            (previous + 1..=UTC9_LAST_YEAR).contains(&row.year),
            "{}: years must be in order and in {UTC9_FIRST_YEAR}..={UTC9_LAST_YEAR}",
            row.at
        );
        assert_ne!(
            row.word,
            chinese(row.year).word,
            "{}: same as the Chinese year",
            row.at
        );
        utc9[(row.year - UTC9_FIRST_YEAR) as usize] = row;
        previous = row.year;
    }
    assert_continuous(utc9);
    writeln!(
        out,
        "/// Years since `UTC9_FIRST_YEAR`, sorted.\npub(crate) static UTC9_OWN_YEARS: [u8; {}] = {:?};",
        own.len(),
        own.iter()
            .map(|row| u8::try_from(row.year - UTC9_FIRST_YEAR).expect("fits in a byte"))
            .collect::<Vec<_>>()
    )
    .unwrap();
    emit_words(&mut out, "UTC9_OWN_WORDS", own.iter().map(|row| row.word));
    out
}

fn emit_words(out: &mut String, name: &str, words: impl ExactSizeIterator<Item = u32>) {
    writeln!(out, "pub(crate) static {name}: [u32; {}] = [", words.len()).unwrap();
    for word in words {
        writeln!(out, "    {word:#08x},").unwrap();
    }
    out.push_str("];\n");
}
