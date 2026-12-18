---
hide: [navigation, toc]
---

<div class="hero" markdown>

# lunar-lite

The Chinese lunar calendar (农历) for Rust and Python:<br>
dates in both directions, leap months, solar terms and the four pillars.

[Quick start](quickstart.md){ .md-button .md-button--primary }
[GitHub](https://github.com/JinyangWang27/lunar-lite-rs){ .md-button }

</div>

<div class="stats" markdown>

[<strong>7.4 ns</strong><span>per conversion, 1850–2150</span>](performance.md)
[<strong>0.19 µs</strong><span>per conversion, from Python</span>](performance.md)
[<strong>9.9 KB</strong><span>added to a native binary, table-only</span>](performance.md)
[<strong>25 KB</strong><span>added to WebAssembly, table-only</span>](performance.md)

</div>

<div class="grid cards" markdown>

-   :lucide-calendar-days: **[Lunar dates](quickstart.md)**

    ---

    Convert any day from 1 to 9999 to its lunar date and back, leap months
    included; dates before 1582-10-15 are Julian. Between 1 CE and 2150 a
    conversion takes a few nanoseconds.

-   :lucide-sun: **[Solar terms](https://docs.rs/lunar-lite/latest/lunar_lite/enum.SolarTerm.html)**

    ---

    The time of each of the 24 solar terms (节气), to the second, in China
    Standard Time.

-   :lucide-orbit: **[Stem-branch and four pillars](https://docs.rs/lunar-lite)**

    ---

    Stem-branch (干支) years, the 时辰 for a clock time, and the four pillars
    (四柱 / 八字) of a moment. [How the calendar works](concepts.md).

-   :lucide-badge-check: **[Checked against published calendars](accuracy/index.md)**

    ---

    Every month where lunar-lite differs from the Hong Kong Observatory or
    the historical calendar, and why.

</div>
