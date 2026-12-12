//! Small, feature-gated utilities for Rust web applications.
//!
//! No feature is enabled by default, so you only compile what you use.
//!
//! | Feature | Module   | Purpose                                          |
//! |---------|----------|--------------------------------------------------|
//! | `date`  | `date`   | Human-readable dates in a chosen time zone       |
//! | `mime`  | `mime`   | Normalised media types                           |
//! | `net`   | `net`    | CIDR blocks, for example for trusted proxies     |
//! | `serde` | `de`     | Lenient deserializers for query and form input   |
//! | `size`  | `size`   | Byte sizes with binary units                     |
//! | `text`  | `text`   | `LIKE` escaping and boolean parsing              |
//! | `time`  | `time`   | Unix millisecond timestamps                      |
//!
//! The `serde` feature also adds `Serialize` and `Deserialize` to the types in
//! `mime`, `net`, `size` and `time`. Use `full` to enable everything.

#![cfg_attr(docsrs, feature(doc_cfg))]

#[cfg(feature = "date")]
pub mod date;
#[cfg(feature = "serde")]
pub mod de;
#[cfg(feature = "mime")]
pub mod mime;
#[cfg(feature = "net")]
pub mod net;
#[cfg(feature = "size")]
pub mod size;
#[cfg(feature = "text")]
pub mod text;
#[cfg(feature = "time")]
pub mod time;
