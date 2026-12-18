"""The words of the accuracy pages, by language. pages.py fills the
{placeholders}; values ending in _html are HTML, the rest plain text."""

TEXT = {
    "en": {
        "lang": "en",
        "language_name": "English",
        "site_name": "lunar-lite accuracy",
        "nav": ["Overview", "Hong Kong Observatory", "Historical calendar", "Other regimes", "Sources"],
        "dark_mode": "Switch to dark mode",
        "light_mode": "Switch to light mode",
        "h1": "How accurate is lunar-lite?",
        "intro_html": (
            '<a href="{repo}">lunar-lite</a> converts between the Gregorian and Chinese '
            "lunar calendars. This site lists every month where it disagrees with a "
            "published calendar, and why. Dates before 1582-10-15 are in the Julian "
            "calendar. Lunar dates are written year/month/day, with 闰 for a leap month."
        ),
        "footer_html": (
            "The historical data and their licences, including sanmiao's MIT "
            'notice: <a href="{licenses}">LICENSE-THIRD-PARTY</a>.'
        ),
        # Summary.
        "summary_h": "Summary",
        "summary_p": (
            "lunar-lite's first day of every lunar month, compared with published calendars."
        ),
        "summary_head": [
            "Period", "Months checked", "Differ", "A day early", "A day late",
            "Numbered differently",
        ],
        "rule_html": (
            "From 1912 on, the calendar follows a rule (GB/T 33661-2017: a month begins "
            "on the day of the new moon at UTC+8, the winter solstice falls in the "
            "eleventh month, and when there are 13 months from one winter-solstice "
            "month up to (not including) the next, the first of them without a major "
            "solar term is the leap month), checked against the "
            '<a href="https://www.hko.gov.hk/en/gts/time/conversion.htm">Hong Kong '
            "Observatory's tables</a>. Before 1912 the right answer is what the "
            "calendar of the time said, whatever its astronomy: lunar-lite is checked "
            "against that historical calendar, not against modern astronomy."
        ),
        "checked_html": (
            "Only months where two datasets have the same first day and the same "
            "month number are checked; in years when the calendar changed which "
            "month starts the year, only the first day. Before 1645 both derive from the same published tables, so they can "
            "share an error; the known errata are corrected. See "
            '<a href="sources/">Sources</a>.'
        ),
        "a_day_early": "a day early",
        "a_day_late": "a day late",
        "numbered_differently": "numbered differently",
        "n_months": "The {n} months",
        # Hong Kong Observatory.
        "hko_h": "1901–2100: Hong Kong Observatory",
        "hko_head": ["First day (HKO)", "Lunar month", "lunar-lite on that day"],
        "hko_note": (
            "The 2057 month's new moon falls within seconds of midnight, which "
            "lunar-lite's model places on the other side."
        ),
        "corrections_h": "Months lunar-lite corrects",
        "corrections_html": (
            "In these months the astronomical model is a day off the Hong Kong "
            "Observatory, and lunar-lite follows the Observatory "
            '(<a href="{url}">corrections.txt</a>).'
        ),
        "corrections_head": ["Lunar month", "First day", "The model's first day"],
        # Historical calendar.
        "historical_h": "1–1911: the historical calendar",
        "periods": [
            ("1–618: 汉 to 隋",
             ("Most are months numbered differently in years whose calendar moved the "
             "first month (改正朔: 新, 9–23; 魏 景初, 237–239), where lunar-lite keeps "
             "the 建寅 numbering.")),
            ("619–1280: 唐 to 宋",
             ("From the 麟德历 (665) until the 授时历 (1281), a month began a day later "
             "when the new moon fell late in the day (进朔). lunar-lite doesn't apply "
             "进朔, which is the likely cause of nearly all the months it starts a day "
             "early; this hasn't been checked month by month. Most months numbered "
             "differently are 武周's 建子 calendar (690–700), 唐肃宗's (761–762), and "
             "year boundaries where lunar-lite's months overlap (659/660, 754/755, "
             "773/774, 1069/1070).")),
            ("1281–1644: 元 and 明",
             ("The 授时历 and 大统历 computed new moons with their own tables and "
             "rules; where these differ from modern astronomy by a few hours, a month "
             "starts a day apart.")),
            ("1645–1911: 清",
             ("The 时宪历 used apparent time at Beijing and the methods of the "
             "历象考成; lunar-lite uses modern astronomy in UTC+8.")),
        ],
        "diff_head": [
            "First day", "Historical month", "lunar-lite on that day",
            "Difference",
        ],
        # Other regimes.
        "regimes_h": "Calendars of other regimes",
        "regimes_html": (
            "When China was divided, rival states issued their own calendars, and the "
            "same day could be a different date in each. lunar-lite follows one line: "
            "曹魏, 晋 and the Southern Dynasties until 陈 fell (589), then 隋, 唐, 五代, "
            "宋, 元, 明 and 清. This is sanmiao's <code>cal_stream</code> 1 before "
            "590-06-09 and 3 after. The others, from sanmiao's other streams:"
        ),
        "regimes_head": [
            "Regime", "sanmiao stream", "Years", "Months starting on another day",
            "Same first day, numbered differently",
        ],
        "regime_summary": "{name}: {n} months",
        "regime_head": [
            "First day", "{name}'s month", "The line on that day",
            "lunar-lite on that day",
        ],
        # Sources.
        "sources_h": "Sources",
        "sources_html": (
            'The historical months come from <a href="https://github.com/PotatoSinology/'
            'sanmiao">sanmiao</a> (MIT, © 2025 Daniel Patrick Morgan), kept only where '
            '<a href="https://ytliu0.github.io/ChineseCalendar/">Yuk Tung Liu\'s Chinese '
            "calendar</a> has the same first day and the same month number. In the "
            "years when the calendar changed which month starts the year (新 9–23, "
            "景初 237–239, 武周 690–700 and 762), Liu numbers the months from the "
            "usual first month, so there only the first day is compared. For 1–1644 both derive from 张培瑜's "
            "《三千五百年历日天象》; Liu applies about 40 published errata to it. Liu's "
            "data is GPL-3.0, so none of it is copied here."
        ),
        "errata_h": "Errata",
        "errata_p": (
            "sanmiao still has these errors of 张培瑜's tables; the checked months use "
            "the corrected date."
        ),
        "errata_head": ["Lunar month", "First day", "Source"],
        "disputed_h": "Months the sources disagree on",
        "disputed_html": (
            "In {n} months sanmiao and Liu disagree, on the first day or on the "
            "month's number, so they are not checked. lunar-lite agrees with sanmiao "
            "in {agree} of them. Both kinds are reported to sanmiao "
            'in <a href="https://github.com/PotatoSinology/sanmiao/issues/4">issue '
            "#4</a>; lunar-lite keeps its answer until one side is shown to be right."
        ),
        "disputed_head": [
            "First day (sanmiao)", "Lunar month (sanmiao)", "Disagreement",
            "lunar-lite on that day", "lunar-lite agrees with sanmiao",
        ],
        "disputed_first_day": "first day",
        "disputed_number": "month number",
        "yes": "yes",
        "no": "no",
    },
    "zh": {
        'lang': 'zh-Hans',
        'language_name': '中文',
        'site_name': 'lunar-lite 准确性',
        'nav': ['概要', '香港天文台', '历史历书', '其他政权的历法', '资料来源'],
        'dark_mode': '切换到深色模式',
        'light_mode': '切换到浅色模式',
        'h1': 'lunar-lite 有多准？',
        'intro_html': '<a href="{repo}">lunar-lite</a> 可在格里历与农历之间互相转换。本站列出所有与公开历书不一致的月份，并说明原因。1582-10-15 以前的日期用儒略历。农历日期按 年/月/日 书写，闰月在月份前加“闰”：例如 23/闰11/1 是 23 年闰十一月初一。',
        'footer_html': '历史数据及其许可（含 sanmiao 的 MIT 许可声明）：<a href="{licenses}">LICENSE-THIRD-PARTY</a>。',
        'summary_h': '概要',
        'summary_p': 'lunar-lite 所得各农历月的初一，与公开历书的比较。',
        'summary_head': ['时期', '核对月数', '不一致', '早一天', '晚一天', '月序不同'],
        'rule_html': '1912 年起，历法依规则推算（GB/T 33661-2017：每月以 UTC+8 的朔日为初一，冬至所在之月为十一月，从一个冬至月起到下一个冬至月之前若有十三个月，其中第一个没有中气的月为闰月），并对照<a href="https://www.hko.gov.hk/sc/gts/time/conversion.htm">香港天文台的历表</a>核对。1912 年以前，以当时所颁历书为准，不论其天文依据如何：lunar-lite 对照的是该历史历书，而非现代天文。',
        'checked_html': '只核对两份数据初一和月序都相同的月份；改正朔的年份只比初一。1645 年以前两者源自同一部已出版的历表，可能有共同的错误；已知的勘误已作订正。见<a href="sources/">资料来源</a>。',
        'a_day_early': '早一天',
        'a_day_late': '晚一天',
        'numbered_differently': '月序不同',
        'n_months': '这 {n} 个月',
        'hko_h': '1901–2100：香港天文台',
        'hko_head': ['初一（天文台）', '农历月', 'lunar-lite 当日'],
        'hko_note': '2057 年该月的朔与午夜相差仅数秒，lunar-lite 的模型把它算在了另一侧。',
        'corrections_h': 'lunar-lite 已改正的月份',
        'corrections_html': '这些月份中，天文模型与香港天文台相差一天，lunar-lite 以天文台为准（<a href="{url}">corrections.txt</a>）。',
        'corrections_head': ['农历月', '初一', '模型所得初一'],
        'historical_h': '1–1911：历史历书',
        'periods': [('1–618：汉至隋', '多数是改正朔年份（新，9–23；魏景初，237–239）的月序不同：这些年份里 lunar-lite 仍按建寅编排月序。'), ('619–1280：唐至宋', '自麟德历（665）至授时历（1281），合朔时刻若在一日中较晚，该月便推迟一天开始（进朔）。lunar-lite 不作进朔处理，这很可能是它几乎所有早一天的月份的成因；尚未逐月核对。月序不同的多为武周的建子历（690–700）、唐肃宗的历（761–762），以及 lunar-lite 的月份相互重叠的年界（659/660、754/755、773/774、1069/1070）。'), ('1281–1644：元、明', '授时历与大统历用各自的表格和规则推算朔；其结果与现代天文相差数小时时，月首便相差一天。'), ('1645–1911：清', '时宪历用北京的真太阳时和历象考成的方法；lunar-lite 用的是 UTC+8 的现代天文推算。')],
        'diff_head': ['初一', '历书月份', 'lunar-lite 当日', '差异'],
        'regimes_h': '其他政权的历法',
        'regimes_html': '中国分裂时，对立的政权各颁行自己的历，同一天在各历中可以是不同的日期。lunar-lite 只循一条主线：曹魏、晋及南朝（至陈亡，589），此后为隋、唐、五代、宋、元、明、清。这相当于 sanmiao 的 <code>cal_stream</code> 在 590-06-09 以前取 1，以后取 3。其余各历，见于 sanmiao 的其他 stream：',
        'regimes_head': ['政权', 'sanmiao stream', '年份', '初一不同的月数', '初一相同、月序不同的月数'],
        'regime_summary': '{name}：{n} 个月',
        'regime_head': ['初一', '{name}的月份', '主线当日', 'lunar-lite 当日'],
        'sources_h': '资料来源',
        'sources_html': '历史月份取自 <a href="https://github.com/PotatoSinology/sanmiao">sanmiao</a>（MIT 许可，© 2025 Daniel Patrick Morgan），仅保留初一与月序都与<a href="https://ytliu0.github.io/ChineseCalendar/">廖育栋的中国历法网站</a>相同的月份。改正朔的年份（新 9–23、景初 237–239、武周 690–700 及 762 年），廖育栋按建寅重新编排月序，故只比初一。1–1644 年两者都源自张培瑜《三千五百年历日天象》；廖育栋据已公开的约 40 处勘误作了订正。廖育栋的数据采用 GPL-3.0 许可，因此这里没有复制其中任何内容。',
        'errata_h': '勘误',
        'errata_p': 'sanmiao 仍保留张培瑜表中的这些错误；核对时采用的是更正后的日期。',
        'errata_head': ['农历月', '初一', '出处'],
        'disputed_h': '各来源有分歧的月份',
        'disputed_html': '有 {n} 个月 sanmiao 与廖育栋的初一或月序不同，故未核对。其中 {agree} 个月 lunar-lite 与 sanmiao 一致。两类分歧都已在 <a href="https://github.com/PotatoSinology/sanmiao/issues/4">issue #4</a> 中报告给 sanmiao；在证明某一方正确之前，lunar-lite 保持原有结果。',
        'disputed_head': ['初一（sanmiao）', '农历月（sanmiao）', '分歧', 'lunar-lite 当日', 'lunar-lite 是否与 sanmiao 一致'],
        'disputed_first_day': '初一',
        'disputed_number': '月序',
        'yes': '是',
        'no': '否',
    },
}  # fmt: skip
