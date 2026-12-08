//! # Freyr UI Components Library for Dioxus.
//!
//! This crate provides a set of customizable UI components for use in Dioxus projects.
//! It allows developers to easily integrate and style components such as navbars, carousels and buttons,
//! with flexible configuration options for color schemes and layouts. Just make it your own!
//!
//! ## Why the name Freyr?
//!
//! Freyr is the norse god of fertility and prosperity and is known for his beauty. Your Dioxus web app should also look good.
//!
//! > ### **Warning:**
//! > **_New components will be added, and some features that already exist may change._**
//! > **Freyr was created out of fun to help me reuse the components I had already used in other project, while I was learning _Rust_ and Dioxus. So I also hope it's going to help you too.**
//!
//! ### **Features**
//! - [x] Buttons
//! - [x] Tabs
//! - [x] Navbar
//! - [x] Accordion
//! - [x] Carousel
//! - [x] Dropdown
//! - [x] Dialog
//! - [x] Spinner
//! - [x] Card
//!
//! All those components have more features than you think. For more information about them please chack them [here](https://docs.rs/freyr/latest/freyr/#functions).
//! ## Key Features
//! - Full customization of colors, sizes, and layouts using configuration structs and enums.
//! - Easy integration into Dioxus web projects.
//!
//!
//! Components include their own styles in the CSS cascade layer `base`. Override them
//! with an application stylesheet or Tailwind CSS v4 utilities. See [`CarouselSimple`]
//! for image and control styling, [`TabsPrimary`] for keyboard navigation and
//! [`FreyrCard`] for an example of adding a class directly to a component.
//!
//! The example uses [`FreyrCard`] and [`Accordion`]. Each component reference lists its full props, defaults and usage.
//!
//! ```rust
//! use dioxus::prelude::*;
//! use freyr::prelude::*;
//!
//! #[component]
//! fn Product() -> Element {
//!     rsx! {
//!         FreyrCard { class: "product-card",
//!             Accordion { title: "Materials", accordion_text: "Linen and cotton." }
//!         }
//!     }
//! }
//! ```
mod accordion;
mod assets;
mod basic_button;
mod carousel;
mod dialog;
mod dropdown;
mod enums;
mod nav_bar;
mod navbar_with_logo;
pub mod prelude;
mod spinner;
pub mod svg;
mod tabs;
mod card;

pub use crate::accordion::*;
pub use crate::basic_button::*;
pub use crate::carousel::*;
pub use crate::dialog::*;
pub use crate::dropdown::*;
pub use crate::enums::accordion_enums::*;
pub use crate::enums::basic_button_enums::*;
pub use crate::enums::carousel_simple_enums::*;
pub use crate::enums::dialog_enums::*;
pub use crate::enums::dropdown_enums::*;
pub use crate::enums::navbar_enums::*;
pub use crate::enums::tabs_enums::*;
pub use crate::nav_bar::*;
pub use crate::spinner::*;
pub use crate::navbar_with_logo::*;
pub use crate::tabs::*;
pub use crate::card::*;
