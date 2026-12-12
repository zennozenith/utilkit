# utilkit

Small, feature-gated utilities for Rust web applications (Rust 2024).

## Installation

```toml
[dependencies]
utilkit = { path = "../utilkit", features = ["size", "mime", "serde"] }
```

## Features

Nothing is enabled by default.

| Feature | Provides                                   | Dependencies          |
|---------|--------------------------------------------|-----------------------|
| `date`  | `date::DateFormatter` (enables `time`)     | `jiff` with time zones|
| `mime`  | `mime::MimeType`                           | `thiserror`           |
| `net`   | `net::Cidr`                                | `thiserror`           |
| `serde` | `de` helpers and serde support on types    | `serde`               |
| `size`  | `size::ByteSize`, `size::SizeUnit`         | `thiserror`           |
| `text`  | `LIKE` escaping, `parse_bool`              | `thiserror`           |
| `time`  | `time::UnixMillis`                         | `jiff`                |
| `full`  | Everything above                           |                       |

## Examples

```rust,ignore
use utilkit::{net::Cidr, size::ByteSize, time::{DAY, UnixMillis}};

let used = ByteSize::from_mb(6553);
let percent = used.percent_of(ByteSize::from_gb(20)); // about 32.0

let trusted: Cidr = "10.0.0.0/8".parse()?;
let expires = UnixMillis::now().saturating_add(DAY);
```

Error types are local to this crate. Map them into your application's error:

```rust,ignore
impl From<utilkit::text::ParseBoolError> for AppError {
    fn from(error: utilkit::text::ParseBoolError) -> Self {
        Self::invalid("invalid_bool_value", error.to_string())
    }
}
```

## Migrating from the in-app `util` module

| Before                          | After                                   |
|---------------------------------|-----------------------------------------|
| `domain::Timestamp`             | `time::UnixMillis`                      |
| `now_ms()`                      | `UnixMillis::now()`                     |
| `today()`                       | `today_utc()`                           |
| `add_ms(ts, d)`                 | `ts.saturating_add(d)`                  |
| `duration_ms`, `days_ms`        | `duration_millis`, `days_millis`        |
| `ms_to_dt(ts)`                  | `ts.to_timestamp()`                     |
| `opt_ms_to_dt(ts)`              | `ts.map(UnixMillis::to_timestamp)`      |
| `DateFormatter::with_tz`        | `DateFormatter::with_time_zone`         |
| `format_date_iso`               | `format_iso`                            |
| `pretty_date_now`               | `format_today_long`                     |
| `format_doc_date(&IsoDate)`     | `format_iso_date(date.as_str())`        |
| `util::serde`                   | `de`                                    |
| `MimeType::type_`, `is_default` | `top_level`, `is_octet_stream`          |
| `SizeUnit::next`                | `SizeUnit::larger`                      |
| `SizeUnit::iter()`              | `SizeUnit::ALL`                         |

## Checks

```sh
cargo fmt --check
cargo clippy --all-targets --all-features
cargo test --all-features
cargo hack --each-feature clippy   # needs cargo-hack
```
