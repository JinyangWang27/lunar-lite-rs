# 快速开始

## Rust

```sh
cargo add lunar-lite
```

```rust
use lunar_lite::{LunarDate, SolarDate, lunar_to_solar, solar_to_lunar};

// 2024 年 2 月 10 日是春节。
let solar = SolarDate { year: 2024, month: 2, day: 10 };
let lunar = solar_to_lunar(solar).unwrap();
assert_eq!(lunar, LunarDate { year: 2024, month: 1, day: 1, is_leap_month: false });
assert_eq!(lunar.to_chinese_string(), "甲辰年正月初一");

assert_eq!(lunar_to_solar(lunar).unwrap(), solar);
```

如果只转换农历 1850 至 2150 年之间的日期，即公历 1850-02-12 至 2151-02-15（输入法、日历小组件通常如此），可以只用查表版本，体积只增加约 2.4 KB，而不是 100 KB：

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

## 接下来

- [README](https://github.com/JinyangWang27/lunar-lite-rs/blob/main/README.zh-CN.md#用法)
  里有更多示例：解析中文写的日期、节气、闰月和四柱。
- 完整的 Rust API（包括每种错误情况）见 [docs.rs](https://docs.rs/lunar-lite)。
- Python API 见 [Python 包的 README](https://github.com/JinyangWang27/lunar-lite-rs/blob/main/python/README.md)（英文）。
- [lunar-lite 有多准？](accuracy/index.md)
