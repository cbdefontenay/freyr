use crate::assets::button_style::BUTTON_STYLES;
use crate::enums::basic_button_enums::{ButtonColor, ButtonProps, ButtonUrl};
use dioxus::prelude::*;

/// Displays a button using `ButtonColor::Freyr` by default. Supplying `link` renders a router
/// link. The optional `class` is added to the button or link.
///
/// # Props
///
/// | Prop | Rust type | Required or default | Use |
/// | --- | --- | --- | --- |
/// | `label` | `String` | Required | Visible button or link text. |
/// | `color` | `ButtonColor` | `Freyr` | Selects the button color scheme. |
/// | `link` | `Option<ButtonUrl>` | `None` | Supply a router destination in `ButtonUrl.url` to render a link. |
/// | `class` | `Option<String>` | `None` | Adds CSS classes to the button or link. |
///
/// # Example
///
/// ```rust
/// use dioxus::prelude::*;
/// use freyr::prelude::*;
///
/// #[component]
/// fn ShippingLink() -> Element {
///     rsx! {
///         BasicButton {
///             label: "Shipping details",
///             link: ButtonUrl { url: "/shipping".into() },
///             color: ButtonColor::Primary,
///             class: "shipping-link",
///         }
///     }
/// }
/// ```
#[component]
pub fn BasicButton(
    #[props(default = ButtonColor::Freyr)] color: ButtonColor,
    label: String,
    link: Option<ButtonUrl>,
    class: Option<String>,
) -> Element {
    let class = class.unwrap_or_default();
    let style_tag = rsx! {
        style { "{BUTTON_STYLES}" }
    };

    rsx! {
        div {
            {style_tag}
            if let Some(link) = link {
                Link { to: "{link.url}", class: "freyr-button {color.to_css_class()} {class}", "{label}"
                }
            } else {
                button { r#type: "button", class: "freyr-button {color.to_css_class()} {class}", "{label}" }
            }
        }
    }
}

/// Calls `onclick` when activated. The default color is `ButtonColor::Freyr`.
///
/// # Props
///
/// | Prop | Rust type | Required or default | Use |
/// | --- | --- | --- | --- |
/// | `label` | `String` | Required | Visible button or link text. |
/// | `color` | `ButtonColor` | `Freyr` | Selects the button color scheme. |
/// | `onclick` | `EventHandler<MouseEvent>` | Required | Callback invoked when the button is activated. |
///
/// # Example
///
/// ```rust
/// use dioxus::prelude::*;
/// use freyr::prelude::*;
///
/// #[component]
/// fn OrderQuantity() -> Element {
///     let mut quantity = use_signal(|| 1u32);
///
///     rsx! {
///         EventButton { label: "Add one jacket", onclick: move |_| quantity += 1 }
///         output { aria_live: "polite", "Quantity: {quantity}" }
///     }
/// }
/// ```
#[component]
pub fn EventButton(props: ButtonProps) -> Element {
    let style_tag = rsx! {
        style { "{BUTTON_STYLES}" }
    };

    rsx! {
        div {
            {style_tag}
            button {
                r#type: "button", class: "freyr-button {props.color.to_css_class()}",
                onclick: move |evt| (props.onclick)(evt),
                {props.label}
            }
        }
    }
}
