use dioxus::prelude::*;

/// Shapes used by the Freyr controls.
#[derive(Clone, Copy, PartialEq)]
pub enum IconName {
    Plus,
    Minus,
    ChevronRight,
    ChevronDown,
    ChevronUp,
    Menu,
    Close,
}

/// Decorative icon sized in pixels. Give its enclosing control an accessible name.
/// # Props
///
/// | Prop | Rust type | Required or default | Use |
/// | --- | --- | --- | --- |
/// | `name` | `IconName` | Required | Shape to draw, for example `IconName::ChevronUp`. |
/// | `size` | `u16` | `24` | Width and height in pixels. |
/// | `color` | `String` | `currentColor` | SVG stroke color. By default it inherits the surrounding text color. |
/// | `class` | `String` | `Empty string` | Classes applied to the SVG. |
#[component]
pub fn Icon(
    name: IconName,
    #[props(default = 24)] size: u16,
    #[props(default = "currentColor".into())] color: String,
    #[props(default)] class: String,
) -> Element {
    let path_data = match name {
        IconName::Plus => "M12 5v14M5 12h14",
        IconName::Minus => "M5 12h14",
        IconName::ChevronRight => "M9 5l7 7-7 7",
        IconName::ChevronDown => "M6 9l6 6 6-6",
        IconName::ChevronUp => "M18 15l-6-6-6 6",
        IconName::Menu => "M4 6h16M4 12h16M4 18h16",
        IconName::Close => "M6 18L18 6M6 6l12 12",
    };
    rsx! {
        svg { xmlns: "http://www.w3.org/2000/svg", view_box: "0 0 24 24",
            width: "{size}", height: "{size}", fill: "none", stroke: color,
            stroke_width: "2", stroke_linecap: "round", stroke_linejoin: "round",
            class, "aria-hidden": "true", "focusable": "false",
            path { d: path_data }
        }
    }
}

/// Two-color spinner graphic. The public [`crate::Spinner`] adds loading semantics and animation.
/// # Props
///
/// | Prop | Rust type | Required or default | Use |
/// | --- | --- | --- | --- |
/// | `width` | `String` | Required | Width of the SVG. |
/// | `height` | `String` | Required | Height of the SVG. |
/// | `color` | `String` | Required | Stroke color of the foreground arc. |
/// | `track` | `String` | Required | Stroke color of the background circle. |
/// | `class` | `String` | `Empty string` | Classes applied to the SVG, including any custom animation. |
#[component]
pub fn SpinnerGlyph(
    width: String,
    height: String,
    color: String,
    track: String,
    #[props(default)] class: String,
) -> Element {
    rsx! {
        svg { xmlns: "http://www.w3.org/2000/svg", view_box: "0 0 64 64", width, height,
            class, fill: "none", stroke_width: "5", "aria-hidden": "true",
            circle { cx: "32", cy: "32", r: "29", stroke: track }
            path { d: "M32 3a29 29 0 0 1 27.6 38", stroke: color, stroke_linecap: "round" }
        }
    }
}
