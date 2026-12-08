use crate::assets::card_styles::CARD_STYLES;
use dioxus::prelude::*;

/// Wraps children in a padded, bordered card. `has_shadow` defaults to false. `class` adds
/// custom CSS or Tailwind utilities to the card itself.
///
/// # Props
///
/// | Prop | Rust type | Required or default | Use |
/// | --- | --- | --- | --- |
/// | `children` | `Element` | Required | Card body, written between the component braces. |
/// | `has_shadow` | `bool` | `false` | Enables the card shadow. |
/// | `class` | `Option<String>` | `None` | Adds CSS or Tailwind classes to the card. |
///
/// # Example
///
/// ```rust
/// use dioxus::prelude::*;
/// use freyr::prelude::*;
///
/// #[component]
/// fn ProductCard() -> Element {
///     let mut saved = use_signal(|| false);
///
///     rsx! {
///         FreyrCard { class: "product-card", has_shadow: true,
///             h2 { "Linen jacket" }
///             p { "Relaxed fit, natural linen." }
///             EventButton {
///                 label: if saved() { "Remove from favorites" } else { "Save to favorites" },
///                 onclick: move |_| saved.toggle(),
///             }
///         }
///     }
/// }
/// ```
#[component]
pub fn FreyrCard(
    children: Element,
    #[props(default)] has_shadow: bool,
    class: Option<String>,
) -> Element {
    let base_class = if has_shadow {
        "card-wrapper card-shadow"
    } else {
        "card-wrapper"
    };

    let class_attr = match class {
        Some(extra) => format!("{base_class} {extra}"),
        None => base_class.to_string(),
    };

    rsx! {
        style { "{CARD_STYLES}" }
        div {
            class: "{class_attr}",
            {children}
        }
    }
}
