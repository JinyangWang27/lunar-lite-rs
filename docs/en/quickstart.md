# Quick start

## Rust

```sh
cargo add lunar-lite
```

```rust
use lunar_lite::{LunarDate, SolarDate, lunar_to_solar, solar_to_lunar};

// 10 February 2024 was Chinese New Year.
let solar = SolarDate { year: 2024, month: 2, day: 10 };
let lunar = solar_to_lunar(solar).unwrap();
assert_eq!(lunar, LunarDate { year: 2024, month: 1, day: 1, is_leap_month: false });
assert_eq!(lunar.to_chinese_string(), "甲辰年正月初一");

assert_eq!(lunar_to_solar(lunar).unwrap(), solar);
```

If you only convert dates in lunar years 1850–2150 (solar dates 1850-02-12 to
2151-02-15), as an input method or a calendar widget does, the table-only build
adds about 2.4 KB instead of 100 KB:

```toml
[dependencies]
lunar-lite = { version = "2", default-features = false }
```

## Python

```sh
pip install lunar-lite
```

```python
import datetime
from lunar_lite import solar_to_lunar

solar_to_lunar(datetime.date(2024, 2, 10)).to_chinese_string()  # '甲辰年正月初一'
```

## Next

- [The README](https://github.com/JinyangWang27/lunar-lite-rs#usage) has
  examples for reading dates written in Chinese, solar terms, leap months and
  the four pillars.
- The full Rust API, with every error case, is on
  [docs.rs](https://docs.rs/lunar-lite).
- The [Python package's README](https://github.com/JinyangWang27/lunar-lite-rs/blob/main/python/README.md)
  covers the Python API.
- [How accurate is lunar-lite?](accuracy/index.md)
