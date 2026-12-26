<!-- 同样的数字也在 README.zh-CN.md 和 python/README.zh-CN.md 里：重新跑基准后要一起更新。 -->

# 性能与体积

## Rust

在 Apple M6 上，对 1850–2150 年间的 4096 个随机日期测得的平均单次耗时：

| | lunar-lite 2.0 | lunar-lite 1.3 | tyme4rs 1.5 |
|---|---:|---:|---:|
| 公历 → 农历 | 7.4 ns | 5,365 ns | 39,984 ns |
| 农历 → 公历 | 7.9 ns | 4,726 ns | 23,294 ns |

公元 1–2150 年之间的转换就是查表，不分配堆内存。这个范围以外的日期由天文模型计算，需要几微秒。tyme4rs 的功能比本库多得多，这里只比较日期转换。想自己跑一遍，见 [`bench/versions`](https://github.com/JinyangWang27/lunar-lite-rs/tree/main/bench/versions)。

## Python

在 Apple M6、Python 3.15 上，一次公历转农历的耗时：

| 包 | 版本 | 随机日期 | 连续日期 |
|---|---|---:|---:|
| lunar-lite | 0.1.0 | 0.19 µs | 0.18 µs |
| lunardate | 0.3.1 | 2.21 µs | 2.63 µs |
| zhdate | 0.1 | 4.27 µs | 4.09 µs |
| sxtwl | 2.0.7 | 80.34 µs | 0.35 µs |
| lunar_python | 1.5.0 | 1,197.91 µs | 284.56 µs |

随机日期是 1901–2099 年间的 1000 天；连续日期是从 2024 年 1 月 1 日起的 1000 天。`sxtwl` 和 `lunar_python` 在连续日期上快得多，因为它们会复用上一个日期的计算结果。这两个库和 lunar-lite 一样不只做日期转换，这里只比较转换。想自己跑一遍，在仓库的 `python/` 目录下运行：

```sh
uv run --group bench bench/bench_solar_to_lunar.py
```

## 体积

如果只需要转换农历 1–2150 年（公历 0001-02-12 至 2151-02-15）的日期，例如用在输入法或日历组件里，可以关闭默认特性，只用查表：

```toml
[dependencies]
lunar-lite = { version = "2", default-features = false }
```

| | 默认 | 只用查表 |
|---|---|---|
| 日期转换 | 公历 1–9999 年 | 农历 1–2150 年（公历 0001-02-12 至 2151-02-15） |
| 闰月、干支纪年、时辰 | ✓ | ✓ |
| 四柱、节气 | ✓ | – |
| 原生程序增加的体积¹ | 108 KB | 9.9 KB |
| WebAssembly 增加的体积¹ | 138 KB | 25 KB |

¹ 在只调用 `solar_to_lunar` 的最小程序里，按体积优化编译测得。
