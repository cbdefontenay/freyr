use crate::svg::SpinnerGlyph;
use dioxus::prelude::*;
use crate::enums::spinner_enums::SpinnerProps;
use crate::assets::spinner_styles::SPINNER_STYLES;

/// Displays a 24 × 24 pixel loading indicator by default. Set `duration_ms` to the time for
/// one turn (default 1000 ms, zero for a static indicator). Reduced motion multiplies the
/// duration by four. Set `spinner_color` and `spinner_bg_color` to change the arc
/// and track.
///
/// # Props
///
/// | Prop | Rust type | Required or default | Use |
/// | --- | --- | --- | --- |
/// | `duration_ms` | `u32` | `1000` | Milliseconds per turn. Zero gives a static indicator. Reduced motion multiplies the duration by four. |
/// | `width` | `Option<String>` | `24px` | Width of the SVG, for example `1.5rem`. |
/// | `height` | `Option<String>` | `24px` | Height of the SVG. |
/// | `spinner_color` | `Option<String>` | `#3795BD` | Color of the rotating arc. |
/// | `spinner_bg_color` | `Option<String>` | `#b4c8d1` | Color of the circular track. |
///
/// # Example
///
/// ```rust
/// use dioxus::prelude::*;
/// use freyr::prelude::*;
///
/// #[component]
/// fn StockStatus(stock: Option<u32>) -> Element {
///     rsx! {
///         div { role: "status",
///             if let Some(quantity) = stock {
///                 "{quantity} jackets available"
///             } else {
///                 Spinner { duration_ms: 500, width: "1.5rem", height: "1.5rem", spinner_color: "#23576b" }
///                 "Checking availability…"
///             }
///         }
///     }
/// }
/// ```
#[component]
pub fn Spinner(props: SpinnerProps) -> Element {
    let height = props.height.unwrap_or_else(|| "24px".to_string());
    let width = props.width.unwrap_or_else(|| "24px".to_string());
    let spinner_color = props.spinner_color.unwrap_or_else(|| "#3795BD".to_string());
    let spinner_bg_color = props.spinner_bg_color.unwrap_or_else(|| "#b4c8d1".to_string());
    

    rsx! {
        style { "{SPINNER_STYLES}" }

        div { role: "img", aria_label: "Loading", style: "--freyr-spinner-duration: {props.duration_ms}ms",
            SpinnerGlyph { width, height, color: spinner_color, track: spinner_bg_color, class: "custom-spinner" }
        }
    }
}
