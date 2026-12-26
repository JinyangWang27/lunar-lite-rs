# Contributing

## Checks

Run these before opening a pull request:

```sh
cargo fmt --check
cargo clippy --all-targets --all-features -- -D warnings
cargo test --all-features
cargo clippy --all-targets --no-default-features -- -D warnings
cargo test --no-default-features
cargo test --no-default-features --features serde
```

CI also tests on Windows and macOS, checks that the library builds with Rust
1.85 and for WebAssembly, builds the docs with warnings denied, and builds the
packaged crate.

The Rust examples in `README.md` and `README.zh-CN.md` run as doctests with the
default features. When you change one README, update the other. The same goes for
`python/README.md` and `python/README.zh-CN.md`.

## Python bindings

[`python/`](python/README.md) holds the PyPI package. It only converts types and
errors: calendar rules belong in the Rust crate. Its README has the build and
test commands. To run ruff and mypy on each commit, install the hooks with
`uvx pre-commit install`.

## Calendar data

| Directory | What it holds |
|---|---|
| [`data/lunar_table/`](data/lunar_table/README.md) | The 1–2150 table, the years that differ at UTC+9, and the corrections. Its README explains how to add a correction and regenerate the table. |
| [`data/astronomical/`](data/astronomical/README.md) | Constants for the astronomical model. |

A correction needs an independent, published calendar that supports it. To settle
a month before 1912 that the sources disagree on, add it with its evidence to
[`resolved.csv`](tools/historical-fixtures/data/resolved.csv) and run `table.py`.

## Test fixtures

Each file in `tests/fixtures/` says in its header where it comes from. To
regenerate them:

| Fixtures | Command |
|---|---|
| `hko_*.csv`, `historical_months.csv` (Hong Kong Observatory, sanmiao), and `tools/historical-fixtures/data/` for the accuracy pages | `uv run tools/historical-fixtures/generate.py <download cache dir>` |
| `kasi_lunar_months.csv` (the Korean calendar) | `uv run tools/utc9-fixtures/generate.py` |
| `naoj_new_moons.csv` (National Astronomical Observatory of Japan) | transcribed by hand from the pages in its header |
| `data/lunar_table/historical_years.txt` (the table for 1–1911, from `historical_months.csv`) | `uv run tools/historical-fixtures/table.py` |
| `histories_shuo_exceptions.csv` (records in the official histories that differ from lunar-lite) | `uv run tools/histories-shuo/generate.py <download cache dir>` |
| `snapshot_*.txt` (lunar-lite's own results, every year) | `LUNAR_LITE_REGENERATE_FIXTURES=1 cargo test --test snapshot` |
| `four_pillars.json` | see below |

A change to lunar-lite's results shows up as a diff in `snapshot_*.txt`:
review it before committing.

The [project site](https://jinyangwang27.github.io/lunar-lite-rs/) is
Markdown in `docs/`, one [Zensical](https://zensical.org/) project per language
(`docs/en.toml` with `docs/en/`, `docs/zh.toml` with `docs/zh/`), sharing the
styles in `docs/stylesheets/`. Its accuracy pages, in `accuracy/`, show numbers
and tables computed from these files as placeholders such as `{{ disputed }}`.
`uv run tools/historical-fixtures/pages.py <output dir>` fills them and builds
both languages into the output directory, which must be new or empty. It fails if
a page uses a value that doesn't exist or a language leaves one out.
`.github/workflows/pages.yml` redeploys the site whenever these files change on
`main`.

### Four-pillar fixtures

`tests/fixtures/four_pillars.json` is generated with the TypeScript
[`lunar-lite`](https://github.com/SylarLong/lunar-lite). Only regenerating it
needs Node.js:

```sh
cd tools/lunar-lite-reference
npm install
npm run generate-four-pillars-fixtures
```

## Benchmarks

[`bench/versions/`](bench/versions/README.md) compares every published version,
and tyme4rs, for speed, size and results.

## Releases

[release-plz](https://release-plz.dev/) manages releases:

1. Merge changes into `main` with a
   [Conventional Commits](https://www.conventionalcommits.org/) title. Mark a
   breaking change with `!`, for example `feat!: ...`. release-plz doesn't
   detect changes to what a Cargo feature includes.
2. release-plz opens or updates a release pull request with the new version and
   changelog. Check both. It lists the commits above the notes written under
   `[Unreleased]`.
3. Merging that pull request publishes to crates.io and creates the tag
   `v<version>` and the GitHub release. This needs the `CARGO_REGISTRY_TOKEN`
   repository secret.

The Python package has the same version as `lunar-lite` (`[workspace.package]`
in `Cargo.toml`) and never goes to crates.io. After a release, the release
workflow starts `.github/workflows/python.yml` on the new `v<version>` tag,
which builds, tests and publishes it to PyPI. To publish again without a new
crate release, for example after a failed run, start `python.yml` by hand on
that tag, or push a `py-v<version>` tag that matches the version. Publishing
needs a [trusted publisher](https://docs.pypi.org/trusted-publishers/) on PyPI
for this repository, the workflow `python.yml` and the environment `pypi`.
