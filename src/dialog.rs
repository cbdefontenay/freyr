use crate::svg::{Icon, IconName};
use crate::assets::dialog_styles::DIALOG_STYLES;
use crate::DialogWithoutButtonProps;
#[allow(non_snake_case)]
use dioxus::prelude::*;

/// Shows the dialog while `show_modal` is true. Both close buttons reset the signal, as does
/// Escape when focus is inside the overlay. Omit `wrap_class` for the default scrollable panel.
/// A nonempty value replaces its wrapper class.
///
/// # Props
///
/// | Prop | Rust type | Required or default | Use |
/// | --- | --- | --- | --- |
/// | `show_modal` | `Signal<bool>` | Required | Set to true to show the dialog. Closing it resets the same signal. |
/// | `dialog_content` | `Option<Element>` | `Placeholder text` | Body of the dialog, supplied with `rsx!`. |
/// | `wrap_class` | `String` | `Empty string` | Nonempty classes replace the default `dialog-wrap` class. |
/// | `close_button_class` | `Option<String>` | `dialog-close-button` | Replacement classes for the footer button. |
/// | `close_button_label` | `Option<String>` | `Close` | Visible text on the footer button. |
/// | `cross_svg_class` | `Option<String>` | `dialog-cross-svg` | Replacement classes for the close icon. |
///
/// # Example
///
/// ```rust
/// use dioxus::prelude::*;
/// use freyr::prelude::*;
///
/// #[component]
/// fn SizeGuide() -> Element {
///     let mut open = use_signal(|| false);
///
///     rsx! {
///         EventButton { label: "View size guide", onclick: move |_| open.set(true) }
///         Dialog {
///             show_modal: open,
///             dialog_content: rsx! {
///                 h2 { "Size guide" }
///                 p { "Measure around the chest. Size M fits 96–101 cm." }
///             },
///             close_button_label: "Back to product",
///         }
///     }
/// }
/// ```
#[component]
pub fn Dialog(mut props: DialogWithoutButtonProps) -> Element {
    rsx! {
        style { "{DIALOG_STYLES}" }
        div {
            if *props.show_modal.read() {
                div { class: "dialog-overlay", onkeydown: move |e| { if e.key() == Key::Named(NamedKey::Escape) { props.show_modal.set(false); } },
                    div {
                        role: "dialog", aria_modal: "true",
                        class: if props.wrap_class.is_empty() {
                            "dialog-wrap".to_string()
                        } else {
                            props.wrap_class.clone()
                        },

                        button {
                            class: "dialog-close-icon", r#type: "button", aria_label: "Close", autofocus: true,
                            onclick: move |_| props.show_modal.set(false),
                            Icon {
                                name: IconName::Close,
                                class: props.cross_svg_class.clone().unwrap_or_else(|| "dialog-cross-svg".into()),
                            }
                        }

                        if let Some(content) = &props.dialog_content {
                            div { class: "dialog-body", {content} }
                        } else {
                            p { class: "dialog-placeholder", "You may add some text here." }
                        }

                        div { class: "dialog-actions",
                            button { r#type: "button",
                                class: if let Some(class) = &props.close_button_class {
                                    class.to_string()
                                } else {
                                    "dialog-close-button"
                                },
                                onclick: move |_| props.show_modal.set(false),
                                if let Some(label) = &props.close_button_label {
                                    {label.clone()}
                                } else {
                                    "Close"
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}