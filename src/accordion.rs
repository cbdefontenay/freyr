use crate::assets::accordion_styles::ACCORDION_STYLES;
use crate::enums::accordion_enums::{AccordionCustomProps, AccordionProps};
use crate::svg::{Icon, IconName};
use crate::AccordionLeftProps;
use dioxus::prelude::*;

/// Expands plain text when the header button is activated. `icon_color` defaults to light. Use
/// `title_class`, `accordion_wrapper` and `accordion_content` to style its parts.
///
/// # Props
///
/// | Prop | Rust type | Required or default | Use |
/// | --- | --- | --- | --- |
/// | `title` | `String` | Required | Text on the toggle button. |
/// | `accordion_text` | `String` | Required | First paragraph in the expanded panel. |
/// | `optional_text` | `Option<String>` | `None` | Second paragraph below the main text. |
/// | `icon_color` | `AccordionIconColor` | `Light` | Stroke color of the plus and minus icons. |
/// | `class` | `Option<String>` | `accordion` | Replaces the default outer container class. |
/// | `title_class` | `Option<String>` | `title-wrapper-default` | Replaces the default class on the title text. |
/// | `accordion_wrapper` | `Option<String>` | `accordion-wrapper-default` | Replaces the default appearance class on the header button. |
/// | `accordion_content` | `Option<String>` | `accordion-content-default open-default` | Replaces the default appearance classes on the expanded panel. |
///
/// # Example
///
/// ```rust
/// use dioxus::prelude::*;
/// use freyr::prelude::*;
///
/// #[component]
/// fn ShippingInfo() -> Element {
///     rsx! {
///         Accordion {
///             title: "Shipping and returns",
///             accordion_text: "Delivery takes two working days.",
///             optional_text: "Return unworn items within 30 days.",
///         }
///     }
/// }
/// ```
#[component]
pub fn Accordion(props: AccordionProps) -> Element {
    let mut menu_open = use_signal(|| false);

    let accordion_class = props
        .class
        .clone()
        .unwrap_or_else(|| String::from("accordion"));
    let accordion_title_class = props
        .title_class
        .clone()
        .unwrap_or_else(|| String::from("title-wrapper-default"));
    let accordion_wrapper = props
        .accordion_wrapper
        .clone()
        .unwrap_or_else(|| String::from("accordion-wrapper-default"));
    let accordion_content = props
        .accordion_content
        .clone()
        .unwrap_or_else(|| String::from("accordion-content-default open-default"));

    rsx! {
        div {
            style { "{ACCORDION_STYLES}" }
            div { class: "{accordion_class}",
                button {
                    r#type: "button", class: "{accordion_wrapper} accordion-wrapper accordion-button",
                    aria_expanded: menu_open(), onclick: move |_| menu_open.toggle(),
                    span { class: "{accordion_title_class}", "{props.title}" }
                    span { class: "icon-wrapper",
                        Icon { name: if menu_open() { IconName::Minus } else { IconName::Plus },
                            color: props.icon_color.as_css_class(), size: 16, class: "icon" }
                    }
                }
                match menu_open() {
                    true => rsx! {
                        div { class: "{accordion_content} accordion-content open",
                            p { {props.accordion_text} }
                            if let Some(extra) = props.optional_text { p { "{extra}" } }
                        }
                    },
                    false => rsx! {},
                }
            }
        }
    }
}

/// Expands a Dioxus element supplied through `accordion_text`. The whole header toggles the
/// content and exposes its expanded state.
///
/// # Props
///
/// | Prop | Rust type | Required or default | Use |
/// | --- | --- | --- | --- |
/// | `title` | `String` | Required | Text on the toggle button. |
/// | `accordion_text` | `Element` | Required | Rich panel content supplied with `rsx!`. |
/// | `icon_color` | `AccordionIconColor` | `Light` | Stroke color of the plus and minus icons. |
/// | `class` | `Option<String>` | `accordion` | Replaces the default outer container class. |
/// | `title_class` | `Option<String>` | `title-wrapper-default` | Replaces the default class on the title text. |
/// | `accordion_wrapper` | `Option<String>` | `accordion-wrapper-default` | Replaces the default appearance class on the header button. |
/// | `accordion_content` | `Option<String>` | `accordion-content-default open-default` | Replaces the default appearance classes on the expanded panel. |
///
/// # Example
///
/// ```rust
/// use dioxus::prelude::*;
/// use freyr::prelude::*;
///
/// #[component]
/// fn CareInstructions() -> Element {
///     rsx! {
///         AccordionCustom {
///             title: "Care instructions",
///             accordion_text: rsx! {
///                 ul { li { "Machine wash at 30°C." } li { "Dry flat." } }
///             },
///         }
///     }
/// }
/// ```
#[component]
pub fn AccordionCustom(props: AccordionCustomProps) -> Element {
    let mut menu_open = use_signal(|| false);
    let accordion_class = props
        .class
        .clone()
        .unwrap_or_else(|| String::from("accordion"));
    let accordion_title_class = props
        .title_class
        .clone()
        .unwrap_or_else(|| String::from("title-wrapper-default"));
    let accordion_wrapper = props
        .accordion_wrapper
        .clone()
        .unwrap_or_else(|| String::from("accordion-wrapper-default"));
    let accordion_content = props
        .accordion_content
        .clone()
        .unwrap_or_else(|| String::from("accordion-content-default open-default"));

    rsx! {
        div {
            style { "{ACCORDION_STYLES}" }
            div { class: "{accordion_class}",
                button {
                    r#type: "button", class: "{accordion_wrapper} accordion-wrapper accordion-button",
                    aria_expanded: menu_open(), onclick: move |_| menu_open.toggle(),
                    span { class: "{accordion_title_class}", "{props.title}" }
                    span { class: "icon-wrapper",
                        Icon { name: if menu_open() { IconName::Minus } else { IconName::Plus },
                            color: props.icon_color.as_css_class(), size: 16, class: "icon" }
                    }
                }
                match menu_open() {
                    true => rsx! {
                        div { class: "{accordion_content} accordion-content open", {props.accordion_text} }
                    },
                    false => rsx! {},
                }
            }
        }
    }
}

/// Places a chevron before the title and accepts children as content. Set
/// `accordion_open_max_height` to a CSS length to limit the open panel and scroll longer
/// content.
///
/// # Props
///
/// | Prop | Rust type | Required or default | Use |
/// | --- | --- | --- | --- |
/// | `title` | `String` | Required | Text beside the chevron. |
/// | `children` | `Element` | Required | Panel contents, written between the component braces. |
/// | `icon_color` | `AccordionIconColor` | `Freyr` | Chevron stroke color. |
/// | `accordion_width` | `Option<String>` | `700px` | Preferred CSS width, capped by the available space. |
/// | `accordion_header_bg_color` | `Option<String>` | `#f2f7f6` | Header background color. |
/// | `accordion_open_max_height` | `Option<String>` | `none` | Maximum open panel height. Longer content scrolls. |
/// | `box_shadow` | `Option<String>` | `0 2px 6px #183b400a` | CSS shadow around the accordion. |
/// | `border_radius` | `Option<String>` | `0.875rem` | Corner radius. |
/// | `title_color` | `Option<String>` | `#183b40` | Header text color. |
/// | `title_font_size` | `Option<String>` | `1rem` | Header font size. |
/// | `title_font_weight` | `Option<String>` | `600` | Header font weight. |
/// | `content_padding` | `Option<String>` | `1rem` | Padding inside the open panel. |
///
/// # Example
///
/// ```rust
/// use dioxus::prelude::*;
/// use freyr::prelude::*;
///
/// #[component]
/// fn Measurements() -> Element {
///     rsx! {
///         AccordionLeft {
///             title: "Garment measurements",
///             accordion_width: "32rem",
///             accordion_open_max_height: "12rem",
///             dl { dt { "Chest" } dd { "102 cm" } dt { "Sleeve" } dd { "64 cm" } }
///         }
///     }
/// }
/// ```
#[component]
pub fn AccordionLeft(props: AccordionLeftProps) -> Element {
    let mut is_open = use_signal(|| false);

    let custom_style = format!(
        r#"

                --accordion-width: {};
                --header-background-color: {};
                --accordion-open-max-height: {};
                --box-shadow: {};
                --border-radius: {};
                --title-color: {};
                --title-font-size: {};
                --title-font-weight: {};
                --content-padding: {};
                --icon-color: {};
    "#,
        props.accordion_width.clone().unwrap_or("700px".into()),
        props
            .accordion_header_bg_color
            .clone()
            .unwrap_or("#f2f7f6".into()),
        props
            .accordion_open_max_height
            .clone()
            .unwrap_or("none".into()),
        props
            .box_shadow
            .clone()
            .unwrap_or("0 2px 6px #183b400a".into()),
        props.border_radius.clone().unwrap_or("0.875rem".into()),
        props.title_color.clone().unwrap_or("#183b40".into()),
        props.title_font_size.clone().unwrap_or("1rem".into()),
        props.title_font_weight.clone().unwrap_or("600".into()),
        props.content_padding.clone().unwrap_or("1rem".into()),
        props.icon_color.as_css_class(),
    );

    rsx! {
        div {
            style { "{ACCORDION_STYLES}" }
            div { class: "accordion-left", style: custom_style,
                button {
                    class: "accordion-left-header", r#type: "button", aria_expanded: is_open(),
                    onclick: move |_| is_open.set(!is_open()),
                    Icon { name: IconName::ChevronRight, size: 20, color: "var(--icon-color)",
                        class: if is_open() { "accordion-left-icon open" } else { "accordion-left-icon" } }
                    span { class: "accordion-left-title", "{props.title}" }
                }
                div { hidden: !is_open(), class: format_args!("accordion-left-content {}", if is_open() { "open" } else { "" }),
                    {props.children}
                }
            }
        }
    }
}
