---
hide: [navigation, toc]
---

<div class="hero" markdown>

# lunar-lite

面向 Rust 与 Python 的农历库：<br>
公历农历双向转换、闰月、节气与四柱。

[快速开始](quickstart.md){ .md-button .md-button--primary }
[GitHub](https://github.com/JinyangWang27/lunar-lite-rs){ .md-button }

</div>

<div class="stats" markdown>

[<strong>7.4 ns</strong><span>一次公历转农历，1850–2150 年</span>](performance.md)
[<strong>0.19 µs</strong><span>同样的转换，从 Python 调用</span>](performance.md)
[<strong>2.4 KB</strong><span>原生程序增加的体积，只用查表</span>](performance.md)
[<strong>17 KB</strong><span>WebAssembly 增加的体积，只用查表</span>](performance.md)

</div>

<div class="grid cards" markdown>

-   :lucide-calendar-days: **[农历日期](quickstart.md)**

    ---

    公元 1 至 9999 年的任意一天都能转成农历，也能转回公历，闰月也在内；1582-10-15
    以前用儒略历。1850 至 2150 年之间，一次转换只需几纳秒。

-   :lucide-sun: **[节气](https://docs.rs/lunar-lite/latest/lunar_lite/enum.SolarTerm.html)**

    ---

    二十四节气各自的交节时刻，精确到秒，用北京时间。

-   :lucide-orbit: **[干支与四柱](https://docs.rs/lunar-lite)**

    ---

    干支纪年、钟点对应的时辰，以及任意时刻的四柱（八字）。[农历的原理](concepts.md)。

-   :lucide-badge-check: **[对照公开历书核对](accuracy/index.md)**

    ---

    凡与香港天文台或历史历书不一致的月份都逐一列出，并说明原因。

</div>
