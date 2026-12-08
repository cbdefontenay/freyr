use crate::svg::{Icon, IconName};
use crate::assets::dropdown_styles::DROPDOWN_STYLES;
use crate::DropdownConfig;
use crate::DropdownButtonConfig;
use dioxus::prelude::*;

/// Displays links and plain labels. Selecting a link closes the menu. Use
/// `DropdownItem::without_url` for a noninteractive label.
///
/// # Props
///
/// | Prop | Rust type | Required or default | Use |
/// | --- | --- | --- | --- |
/// | `config_dropdown` | `DropdownConfig` | Required | Defines the menu trigger, items with optional links, and menu colors. |
///
/// **Fields of `DropdownConfig`**
///
/// Supply every field in a Rust struct literal. For an optional field, pass `None` to use the behavior shown below.
///
/// | Field | Rust type | Required or default | Use |
/// | --- | --- | --- | --- |
/// | `title` | `String` | Required | Text on the menu trigger. |
/// | `label` | `Vec<DropdownItem>` | Required | Each item has a `label` and an optional `url`. Use `None` for plain text. |
/// | `background_color` | `DropdownColorScheme` | Required | Background of the trigger and menu. |
/// | `title_color` | `DropdownTitleColor` | Required | Trigger text color. |
/// | `labels_color` | `DropdownLabelsColor` | Required | Menu item text color. |
/// | `hover_color` | `DropdownHoverColor` | Required | Background color on item hover. |
///
/// # Example
///
/// ```rust
/// use dioxus::prelude::*;
/// use freyr::prelude::*;
///
/// #[component]
/// fn HelpMenu() -> Element {
///     let config_dropdown = DropdownConfig {
///         title: "Customer service".into(),
///         label: vec![
///             DropdownItem::new("Shipping", Some("/shipping".into())),
///             DropdownItem::without_url("Weekdays, 9 am to 5 pm"),
///         ],
///         background_color: DropdownColorScheme::Dark,
///         title_color: DropdownTitleColor::Light,
///         labels_color: DropdownLabelsColor::Light,
///         hover_color: DropdownHoverColor::Custom("#34515b"),
///     };
///
///     rsx! {
///         DropdownMenu { config_dropdown }
///     }
/// }
/// ```
#[component]
pub fn DropdownMenu(config_dropdown: DropdownConfig) -> Element {
    let mut is_open = use_signal(|| false);

    let style_tag = rsx! {
        style { "{DROPDOWN_STYLES}" }
    };


    rsx! {
        {style_tag},
            if is_open() {
                div {
                    class: "dropdown-overlay",
                    onclick: move |_| is_open.set(false),
                }
            }
        div {
            div { class: "dropdown",
                button {
                    class: "dropdown-toggle", r#type: "button", aria_expanded: is_open(),
                    style: "--freyr-menu-bg: {config_dropdown.background_color.as_css_class()}; --freyr-menu-text: {config_dropdown.title_color.as_css_class()};",
                    onclick: move |_| is_open.set(!is_open()),
                    "{config_dropdown.title}"

                    Icon {
                        name: if is_open() { IconName::ChevronUp } else { IconName::ChevronDown },
                        size: 16,
                        class: if is_open() { "feather feather-chevron-up" } else { "feather feather-chevron-down" },
                    }
                }

                div {
                    match is_open() {
                        true => {
                            rsx! {
                                div {
                                    class: "dropdown-content",
                                    style: "--freyr-menu-bg: {config_dropdown.background_color.as_css_class()}; --freyr-menu-text: {config_dropdown.labels_color.as_css_class()};",
                                    for item in config_dropdown.label {
                                        if let Some(url) = &item.url {
                                            Link {
                                                class: "link",
                                                to: url.clone(), onclick: move |_| is_open.set(false),
                                                style: "--freyr-menu-text: {config_dropdown.labels_color.as_css_class()}; --custom_color: {config_dropdown.hover_color.as_css_class()};",
                                                "{item.label}"
                                            }
                                        } else {
                                            span {
                                                class: "link",
                                                style: "--freyr-menu-text: {config_dropdown.labels_color.as_css_class()};",
                                                "{item.label}"
                                            }
                                        }
                                    }
                                }
                            }
                        }
                        false => {
                            rsx! {}
                        }
                    }
                }
            }
        }
    }
}

/// Displays a button for each label and handler pair. Selecting an action closes the menu and
/// calls the corresponding handler.
///
/// # Props
///
/// | Prop | Rust type | Required or default | Use |
/// | --- | --- | --- | --- |
/// | `config_dropdown` | `DropdownButtonConfig` | Required | Defines the trigger, action labels, matching click handlers and menu colors. |
///
/// **Fields of `DropdownButtonConfig`**
///
/// Supply every field in a Rust struct literal. For an optional field, pass `None` to use the behavior shown below.
///
/// | Field | Rust type | Required or default | Use |
/// | --- | --- | --- | --- |
/// | `title` | `String` | Required | Text on the menu trigger. |
/// | `labels` | `Vec<String>` | Required | Visible action labels. |
/// | `onclick` | `Vec<EventHandler<MouseEvent>>` | Required | One handler per label in matching order. |
/// | `background_color` | `DropdownColorScheme` | Required | Background of the trigger and menu. |
/// | `title_color` | `DropdownTitleColor` | Required | Trigger text color. |
/// | `labels_color` | `DropdownLabelsColor` | Required | Menu item text color. |
/// | `hover_color` | `DropdownHoverColor` | Required | Background color on item hover. |
///
/// # Example
///
/// ```rust
/// use dioxus::prelude::*;
/// use freyr::prelude::*;
///
/// #[component]
/// fn CurrencyPicker() -> Element {
///     let mut currency = use_signal(|| "EUR");
///     let config_dropdown = DropdownButtonConfig {
///         title: "Currency".into(),
///         labels: vec!["Euros".into(), "US dollars".into()],
///         onclick: vec![
///             EventHandler::new(move |_| currency.set("EUR")),
///             EventHandler::new(move |_| currency.set("USD")),
///         ],
///         background_color: DropdownColorScheme::Dark,
///         title_color: DropdownTitleColor::Light,
///         labels_color: DropdownLabelsColor::Light,
///         hover_color: DropdownHoverColor::Custom("#34515b"),
///     };
///
///     rsx! {
///         DropdownMenuButton { config_dropdown }
///         output { "Prices shown in {currency}" }
///     }
/// }
/// ```
#[component]
pub fn DropdownMenuButton(config_dropdown: DropdownButtonConfig) -> Element {
    let mut is_open = use_signal(|| false);

    let style_tag = rsx! {
        style { "{DROPDOWN_STYLES}" }
    };


    rsx! {
        {style_tag},
            if is_open() {
                div {
                    class: "dropdown-overlay",
                    onclick: move |_| is_open.set(false),
                }
            }
        div {
            div { class: "dropdown",

                button {
                    class: "dropdown-toggle", r#type: "button", aria_expanded: is_open(),
                    style: "--freyr-menu-bg: {config_dropdown.background_color.as_css_class()}; --freyr-menu-text: {config_dropdown.title_color.as_css_class()};",
                    onclick: move |_| is_open.set(!is_open()),
                    "{config_dropdown.title}"

                    Icon {
                        name: if is_open() { IconName::ChevronUp } else { IconName::ChevronDown },
                        size: 16,
                        class: if is_open() { "feather feather-chevron-up" } else { "feather feather-chevron-down" },
                    }
                }

                div {
                    match is_open() {
                        true => {
                            rsx! {
                                div {
                                    class: "dropdown-content",
                                    style: "--freyr-menu-bg: {config_dropdown.background_color.as_css_class()}; --freyr-menu-text: {config_dropdown.labels_color.as_css_class()};",
                                    for (label , onclick_handler) in config_dropdown.labels.iter().zip(config_dropdown.onclick.iter()) {
                                        button {
                                            r#type: "button", onclick: { let handler = *onclick_handler; move |event| { is_open.set(false); handler.call(event); } },
                                            class: "button-config",
                                            style: "--freyr-menu-text: {config_dropdown.labels_color.as_css_class()}; --custom_color: {config_dropdown.hover_color.as_css_class()};",
                                            "{label}"
                                        }
                                    }
                                }
                            }
                        }
                        false => rsx! {},
                    }
                }
            }
        }
    }
}
