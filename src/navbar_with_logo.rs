use crate::svg::{Icon, IconName};
use crate::assets::navbar_style::NAVBAR_STYLES;
use crate::enums::navbar_enums::NavbarWithLogoConfig;
use crate::Orientation;
use dioxus::prelude::*;

/// Uses an image link as the header. Configure `logo_src`, `logo_alt` and `logo_url` on
/// `NavbarWithLogoConfig`. The menu responds to its container width.
///
/// # Props
///
/// | Prop | Rust type | Required or default | Use |
/// | --- | --- | --- | --- |
/// | `navbar_logo_config` | `NavbarWithLogoConfig` | Required | Sets the logo asset, its destination and alternative text, plus navigation links and colors. |
///
/// **Fields of `NavbarWithLogoConfig`**
///
/// Supply every field in a Rust struct literal. For an optional field, pass `None` to use the behavior shown below.
///
/// | Field | Rust type | Required or default | Use |
/// | --- | --- | --- | --- |
/// | `logo_src` | `Asset` | Required | Dioxus image asset. |
/// | `logo_url` | `String` | Required | Destination when the logo is activated. |
/// | `logo_alt` | `String` | Required | Alternative text for the image link. |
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
/// fn StoreNavigation(logo: Asset) -> Element {
///     let navbar_logo_config = NavbarWithLogoConfig {
///         logo_src: logo,
///         logo_alt: "Studio home".into(),
///         logo_url: "/".into(),
///         nav_items: vec!["Shipping".into()],
///         nav_links: vec!["/shipping".into()],
///         orientation: Some(Orientation::Right),
///         background_color: ColorScheme::Dark,
///         nav_item_color: NavItemsColor::Light,
///         icon_color: IconColor::White,
///     };
///
///     rsx! {
///         NavbarWithLogo { navbar_logo_config }
///     }
/// }
/// ```
#[component]
pub fn NavbarWithLogo(navbar_logo_config: NavbarWithLogoConfig) -> Element {
    let mut menu_open = use_signal(|| false);
    let orientation_class = match navbar_logo_config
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
                style: "--freyr-nav-bg: {navbar_logo_config.background_color.as_css_class()};",

                div { class: "nav-div",

                    Link { to: "{navbar_logo_config.logo_url}",
                        img {
                            class: "nav-logo",
                            src: "{navbar_logo_config.logo_src}",
                            alt: "{navbar_logo_config.logo_alt}",
                        }
                    }

                    button {
                        class: "hamburger", r#type: "button", aria_label: "Menu", aria_expanded: menu_open(),
                        onclick: move |_| menu_open.set(!menu_open()),

                        Icon {
                            name: if menu_open() { IconName::Close } else { IconName::Menu },
                            size: 32, color: navbar_logo_config.icon_color.as_css_class(),
                        }
                    }
                }

                div {
                    class: match menu_open() {
                        true => "menu open",
                        false => "menu",
                    },
                    style: "--freyr-nav-bg: {navbar_logo_config.background_color.as_css_class()};",

                    div { class: "{orientation_class}",
                        for (item , link) in navbar_logo_config.nav_items.iter().zip(navbar_logo_config.nav_links.iter()) {
                            Link {
                                class: "menu-item",
                                to: "{link}",
                                style: "--freyr-nav-text: {navbar_logo_config.nav_item_color.as_css_class()};",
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
