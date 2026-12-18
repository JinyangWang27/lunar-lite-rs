# Lunar-year table

Source data for the compact lunar-year table, which covers lunar years
`1850..=2150`.

| File | What |
|---|---|
| `lunar_years.txt` | One row per lunar year: New Year's Day, the leap month, and every month's length. **Generated.** |
| `corrections.txt` | Historical month-start corrections applied on top of the astronomical backend, each with its source. |

`build.rs` checks `lunar_years.txt` (consecutive years, months of 29 or 30
days, every year starting where the previous one ended). It then packs each
row into one `u32` in `$OUT_DIR/lunar_table.rs`, about 1.2 KiB in all. Nothing
is read at runtime.

## Regenerating

`lunar_years.txt` is generated from the astronomical backend with
`corrections.txt` applied. The unit test
`table::tests::table_matches_astronomical_backend_plus_corrections`
recomputes the whole file from scratch and fails if it differs from the
committed copy. It runs in CI with the default features. To regenerate after
changing the backend or the corrections:

```sh
LUNAR_LITE_REGENERATE_TABLE=1 cargo test --lib table::tests
cargo test   # rebuild with the new data and verify
```

## Adding a correction

Only add a row when an independent, published calendar supports it. Name the
source in the file header or the row's comment, and record the date the
astronomical backend produced in the row's comment. The table test
(`table::tests`) checks that the backend gives that date and that it is exactly
one day away; `tests/historical_corrections.rs` checks that lunar-lite gives the
corrected date.
