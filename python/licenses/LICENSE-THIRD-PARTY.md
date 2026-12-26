# Third-Party Licenses

`lunar-lite` includes an internal astronomical backend for new-moon and
solar-term calculation. Portions of that backend — including numerical series
constants, ΔT tables, calibration tables, the compressed leap-month encoding,
and several calculation formulas — are adapted from the MIT-licensed project
[`6tail/tyme4rs`](https://github.com/6tail/tyme4rs).

This is an independent adaptation. It does not imply any endorsement of, or
collaboration or affiliation with, `6tail` or the `tyme4rs` project.

The test fixture `tests/fixtures/historical_months.csv` is derived from the
lunar table of the MIT-licensed project
[`PotatoSinology/sanmiao`](https://github.com/PotatoSinology/sanmiao). It is not
part of the published crate.

The test fixture `tests/fixtures/kasi_lunar_months.csv` is derived from the
calendar data in the MIT-licensed package
[`korean-lunar-calendar`](https://pypi.org/project/korean-lunar-calendar/). It is
not part of the published crate.

The test fixture `tests/fixtures/histories_shuo_exceptions.csv`, and the
records that `tests/histories_shuo.rs` checks, are drawn from the text of the
official histories in the Hugging Face dataset
[`JinyangWang27/chinese-official-histories`](https://huggingface.co/datasets/JinyangWang27/chinese-official-histories)
(CC BY 4.0, revision 8ef7898), the parquet version of
[`JinyangWang27/26-histories`](https://github.com/JinyangWang27/26-histories)
(MIT), with era names from sanmiao's era table. They are not part of the published
crate.

The upstream MIT license notices are reproduced below as required.

## 6tail/tyme4rs

```
MIT License

Copyright (c) 2024 6tail

Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all
copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
SOFTWARE.
```

## PotatoSinology/sanmiao

```
Copyright © 2025 Daniel Patrick MORGAN

Permission is hereby granted, free of charge, to any person
obtaining a copy of this software and associated documentation
files (the "Software"), to deal in the Software without
restriction, including without limitation the rights to use,
copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the
Software is furnished to do so, subject to the following
conditions:

The above copyright notice and this permission notice shall be
included in all copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND,
EXPRESS OR IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES
OF MERCHANTABILITY, FITNESS FOR A PARTICULAR PURPOSE AND
NONINFRINGEMENT. IN NO EVENT SHALL THE AUTHORS OR COPYRIGHT
HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER LIABILITY,
WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING
FROM, OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR
OTHER DEALINGS IN THE SOFTWARE.
```

## usingsky/korean_lunar_calendar_py

```
Copyright (c) 2018-2026 Jinil Lee <usingsky@gmail.com>

Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all
copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
SOFTWARE.
```
