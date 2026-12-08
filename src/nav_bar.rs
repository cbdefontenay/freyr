use crate::svg::{Icon, IconName};
use crate::assets::navbar_style::NAVBAR_STYLES;
use crate::enums::navbar_enums::NavbarConfig;
use crate::DropdownConfig;
use crate::{DropdownButtonConfig, DropdownMenu, DropdownMenuButton, Orientation};
use dioxus::prelude::*;

/// Displays configured links and an optional text header inside a Dioxus router. All navbar
/// variants switch to a menu button when their container is 38rem wide or narrower.
///
/// # Props
///
/// | Prop | Rust type | Required or default | Use |
/// | --- | --- | --- | --- |
/// | `navbar_config` | `NavbarConfig` | Required | Sets the header, navigation links, alignment and colors. |
///
/// **Fields of `NavbarConfig`**
///
/// Supply every field in a Rust struct literal. For an optional field, pass `None` to use the behavior shown below.
///
/// | Field | Rust type | Required or default | Use |
/// | --- | --- | --- | --- |
/// | `nav_header` | `Option<String>` | `None hides header` | Brand text linked to the home page. |
/// | `header_color` | `HeaderColor` | Required | Brand text color. |
/// | `nav_items` | `Vec<String>` | Required | Link labels in display order. |
/// | `nav_links` | `Vec<String>` | Required | Destinations paired with labels by index. Supply one per label. |
/// | `orientation` | `Option<Orientation>` | `Right when None` | Alignment of the navigation links. |
/// | `background_color` | `ColorScheme` | Required | Navigation bar background. |
/// | `nav_item_color` | `NavItemsColor` | Required | Link text color. |
/// | `icon_color` | `IconColor` | Required | Color of the mobile menu and close icons. |
///
/// # Example
///
/// ```rust
/// use dioxus::prelude::*;
/// use freyr::prelude::*;
///
/// #[component]
/// fn StoreNavigation() -> Element {
///     let navbar_config = NavbarConfig {
///         nav_header: Some("Studio".into()),
///         nav_items: vec!["Catalog".into(), "Shipping".into()],
///         nav_links: vec!["/".into(), "/shipping".into()],
///         orientation: Some(Orientation::Right),
///         background_color: ColorScheme::Dark,
///         header_color: HeaderColor::Light,
///         nav_item_color: NavItemsColor::Light,
///         icon_color: IconColor::White,
///     };
///
///     rsx! {
///         Navbar { navbar_config }
///     }
/// }
/// ```
#[component]
pub fn Navbar(navbar_config: NavbarConfig) -> Element {
    let mut menu_open = use_signal(|| false);
    let orientation_class = match navbar_config
        .orientation
        .clone()
        .unwrap_or(Orientation::Right)
    {
        Orientation::Left => "menu-items left",
        Orientation::Center => "menu-items center",
        Orientation::Right => "menu-items right",
    };

    rsx! {
        div { class: "freyr-navigation",
            style { "{NAVBAR_STYLES}" }

            nav {
                class: "navbar",
                style: "--freyr-nav-bg: {navbar_config.background_color.as_css_class()};",

                div { class: "nav-div",

                    div { class: "",
                        match &navbar_config.nav_header {
                            Some(header) => rsx! {
                                div {
                                    class: "nav-header-wrapper",
                                    style: "--freyr-nav-text: {navbar_config.header_color.as_css_class()};",
                                    Link { to: "/", "{header}" }
                                }
                            },
                            None => rsx! {
                                div { class: "no-nav-header",
                                    span { "" }
                                }
                            },
                        }
                    }

                    button {
                        class: "hamburger", r#type: "button", aria_label: "Menu", aria_expanded: menu_open(),
                        onclick: move |_| menu_open.set(!menu_open()),

                        Icon {
                            name: if menu_open() { IconName::Close } else { IconName::Menu },
                            size: 32, color: navbar_config.icon_color.as_css_class(),
                        }
                    }
                }

                div {
                    class: match menu_open() {
                        true => "menu open",
                        false => "menu",
                    },
                    style: "--freyr-nav-bg: {navbar_config.background_color.as_css_class()};",

                    div { class: "{orientation_class}",
                        for (item , link) in navbar_config.nav_items.iter().zip(navbar_config.nav_links.iter()) {
                            Link {
                                class: "menu-item",
                                to: "{link}",
                                style: "--freyr-nav-text: {navbar_config.nav_item_color.as_css_class()};",
                                onclick: move |_| menu_open.set(false),
                                "{item}"
                            }
                        }
                    }
                }
            }
        }
    }
}

/// Adds a dropdown with links and text labels to [`crate::Navbar`]. Supply a `DropdownConfig`
/// for the menu.
///
/// # Props
///
/// | Prop | Rust type | Required or default | Use |
/// | --- | --- | --- | --- |
/// | `navbar_config` | `NavbarConfig` | Required | Sets the header, navigation links, alignment and colors. |
/// | `config_dropdown` | `DropdownConfig` | Required | Defines the menu trigger, items with optional links, and menu colors. |
///
/// **Fields of `NavbarConfig`**
///
/// Supply every field in a Rust struct literal. For an optional field, pass `None` to use the behavior shown below.
///
/// | Field | Rust type | Required or default | Use |
/// | --- | --- | --- | --- |
/// | `nav_header` | `Option<String>` | `None hides header` | Brand text linked to the home page. |
/// | `header_color` | `HeaderColor` | Required | Brand text color. |
/// | `nav_items` | `Vec<String>` | Required | Link labels in display order. |
/// | `nav_links` | `Vec<String>` | Required | Destinations paired with labels by index. Supply one per label. |
/// | `orientation` | `Option<Orientation>` | `Right when None` | Alignment of the navigation links. |
/// | `background_color` | `ColorScheme` | Required | Navigation bar background. |
/// | `nav_item_color` | `NavItemsColor` | Required | Link text color. |
/// | `icon_color` | `IconColor` | Required | Color of the mobile menu and close icons. |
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
/// fn StoreNavigation() -> Element {
///     let navbar_config = NavbarConfig {
///         nav_header: Some("Studio".into()),
///         nav_items: vec!["Catalog".into(), "Shipping".into()],
///         nav_links: vec!["/".into(), "/shipping".into()],
///         orientation: Some(Orientation::Right),
///         background_color: ColorScheme::Dark,
///         header_color: HeaderColor::Light,
///         nav_item_color: NavItemsColor::Light,
///         icon_color: IconColor::White,
///     };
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
///         NavbarDropdown { navbar_config, config_dropdown }
///     }
/// }
/// ```
#[component]
pub fn NavbarDropdown(navbar_config: NavbarConfig, config_dropdown: DropdownConfig) -> Element {
    let mut menu_open = use_signal(|| false);
    let _dropdown_open = use_signal(|| None::<usize>);
    let orientation_class = match navbar_config
        .orientation
        .clone()
        .unwrap_or(Orientation::Right)
    {
        Orientation::Left => "menu-items left",
        Orientation::Center => "menu-items center",
        Orientation::Right => "menu-items right",
    };

    let has_header = navbar_config.nav_header.is_some();
    let navbar_class = if has_header {
        "navbar"
    } else {
        "navbar no-header"
    };

    rsx! {
        div { class: "freyr-navigation",
            style { "{NAVBAR_STYLES}" }

            nav {
                class: "{navbar_class}",
                style: "--freyr-nav-bg: {navbar_config.background_color.as_css_class()};",
                div { class: "nav-div",

                    div { class: "",
                        match &navbar_config.nav_header {
                            Some(header) => rsx! {
                                div {
                                    class: "nav-header-wrapper",
                                    style: "--freyr-nav-text: {navbar_config.header_color.as_css_class()};",
                                    Link { to: "/", "{header}" }
                                }
                            },
                            None => rsx! {
                                div { class: "no-nav-header",
                                    span { "" }
                                }
                            },
                        }
                    }

                    button {
                        class: "hamburger", r#type: "button", aria_label: "Menu", aria_expanded: menu_open(),
                        onclick: move |_| menu_open.set(!menu_open()),

                        Icon {
                            name: if menu_open() { IconName::Close } else { IconName::Menu },
                            size: 32, color: navbar_config.icon_color.as_css_class(),
                        }
                    }
                }

                div {
                    class: match menu_open() {
                        true => "menu open",
                        false => "menu",
                    },
                    style: "--freyr-nav-bg: {navbar_config.background_color.as_css_class()};",

                    div { class: "{orientation_class}",
                        for (item , link) in navbar_config.nav_items.iter().zip(navbar_config.nav_links.iter()) {
                            Link {
                                class: "menu-item",
                                to: "{link}",
                                style: "--freyr-nav-text: {navbar_config.nav_item_color.as_css_class()};",
                                onclick: move |_| menu_open.set(false),
                                "{item}"
                            }
                        }
                        div { class: "dropdown-navbar",
                            DropdownMenu { config_dropdown: config_dropdown.clone() }
                        }
                    }
                }
            }
        }
    }
}

/// Adds a dropdown of actions to [`crate::Navbar`]. Each label is paired with the handler at
/// the same index.
///
/// # Props
///
/// | Prop | Rust type | Required or default | Use |
/// | --- | --- | --- | --- |
/// | `navbar_config` | `NavbarConfig` | Required | Sets the header, navigation links, alignment and colors. |
/// | `config_dropdown` | `DropdownButtonConfig` | Required | Defines the trigger, action labels, matching click handlers and menu colors. |
///
/// **Fields of `NavbarConfig`**
///
/// Supply every field in a Rust struct literal. For an optional field, pass `None` to use the behavior shown below.
///
/// | Field | Rust type | Required or default | Use |
/// | --- | --- | --- | --- |
/// | `nav_header` | `Option<String>` | `None hides header` | Brand text linked to the home page. |
/// | `header_color` | `HeaderColor` | Required | Brand text color. |
/// | `nav_items` | `Vec<String>` | Required | Link labels in display order. |
/// | `nav_links` | `Vec<String>` | Required | Destinations paired with labels by index. Supply one per label. |
/// | `orientation` | `Option<Orientation>` | `Right when None` | Alignment of the navigation links. |
/// | `background_color` | `ColorScheme` | Required | Navigation bar background. |
/// | `nav_item_color` | `NavItemsColor` | Required | Link text color. |
/// | `icon_color` | `IconColor` | Required | Color of the mobile menu and close icons. |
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
/// fn StoreNavigation() -> Element {
///     let navbar_config = NavbarConfig {
///         nav_header: Some("Studio".into()),
///         nav_items: vec!["Catalog".into(), "Shipping".into()],
///         nav_links: vec!["/".into(), "/shipping".into()],
///         orientation: Some(Orientation::Right),
///         background_color: ColorScheme::Dark,
///         header_color: HeaderColor::Light,
///         nav_item_color: NavItemsColor::Light,
///         icon_color: IconColor::White,
///     };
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
///         NavbarDropdownButtons { navbar_config, config_dropdown }
///         output { "Prices shown in {currency}" }
///     }
/// }
/// ```
#[component]
pub fn NavbarDropdownButtons(
    navbar_config: NavbarConfig,
    config_dropdown: DropdownButtonConfig,
) -> Element {
    let mut menu_open = use_signal(|| false);
    let _dropdown_open = use_signal(|| None::<usize>);
    let orientation_class = match navbar_config
        .orientation
        .clone()
        .unwrap_or(Orientation::Right)
    {
        Orientation::Left => "menu-items left",
        Orientation::Center => "menu-items center",
        Orientation::Right => "menu-items right",
    };

    rsx! {
        div { class: "freyr-navigation",
            style { "{NAVBAR_STYLES}" }

            nav {
                class: "navbar",
                style: "--freyr-nav-bg: {navbar_config.background_color.as_css_class()};",

                div { class: "nav-div",
                    div { class: "",
                        match &navbar_config.nav_header {
                            Some(header) => rsx! {
                                div {
                                    class: "nav-header-wrapper",
                                    style: "--freyr-nav-text: {navbar_config.header_color.as_css_class()};",
                                    Link { to: "/", "{header}" }
                                }
                            },
                            None => rsx! {
                                div { class: "no-nav-header",
                                    span { "" }
                                }
                            },
                        }
                    }
                    button {
                        class: "hamburger", r#type: "button", aria_label: "Menu", aria_expanded: menu_open(),
                        onclick: move |_| menu_open.set(!menu_open()),

                        Icon {
                            name: if menu_open() { IconName::Close } else { IconName::Menu },
                            size: 32, color: navbar_config.icon_color.as_css_class(),
                        }
                    }
                }

                div {
                    class: match menu_open() {
                        true => "menu open",
                        false => "menu",
                    },
                    style: "--freyr-nav-bg: {navbar_config.background_color.as_css_class()};",

                    div { class: "{orientation_class}",
                        for (item , link) in navbar_config.nav_items.iter().zip(navbar_config.nav_links.iter()) {
                            Link {
                                class: "menu-item",
                                to: "{link}",
                                style: "--freyr-nav-text: {navbar_config.nav_item_color.as_css_class()};",
                                onclick: move |_| menu_open.set(false),
                                "{item}"
                            }
                        }
                        div { class: "dropdown-navbar",
                            DropdownMenuButton { config_dropdown: config_dropdown.clone() }
                        }
                    }
                }
            }
        }
    }
}
