//! Reusable SVG components. Decorative icons inherit the surrounding text color.
//!
//! **Icon props**
//!
//! | Prop | Rust type | Required or default | Use |
//! | --- | --- | --- | --- |
//! | `name` | `IconName` | Required | Shape to draw, for example `IconName::ChevronUp`. |
//! | `size` | `u16` | `24` | Width and height in pixels. |
//! | `color` | `String` | `currentColor` | SVG stroke color. By default it inherits the surrounding text color. |
//! | `class` | `String` | `Empty string` | Classes applied to the SVG. |
//!
//! ```rust
//! use dioxus::prelude::*;
//! use freyr::svg::{Icon, IconName};
//!
//! #[component]
//! fn BackToTop() -> Element {
//!     rsx! { a { href: "#top", Icon { name: IconName::ChevronUp, size: 16 } "Back to top" } }
//! }
//! ```

mod icons;

pub use icons::{Icon, IconName, SpinnerGlyph};
