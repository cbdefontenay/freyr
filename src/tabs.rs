use crate::{assets::tabs_styles::TABS_STYLES, TabsColor, TabsProps, TabsSecondaryProps};
use dioxus::prelude::*;

/// Displays underlined tabs. Labels and optional panel elements are paired by index. The first
/// tab is selected initially. Left and Right cycle through tabs, and Home and End select the
/// first and last. The tab strip scrolls horizontally when space is limited.
///
/// # Props
///
/// | Prop | Rust type | Required or default | Use |
/// | --- | --- | --- | --- |
/// | `tabs_names` | `Vec<String>` | Required | Tab button labels in display order. |
/// | `custom_texts` | `Option<Vec<Element>>` | `None` | Panel contents paired with the labels by index. Missing entries leave an empty panel. |
/// | `custom_color` | `Option<TabsColor>` | `Freyr accent` | Color of the active tab. Use `TabsColor::Custom` for a CSS color. |
///
/// # Example
///
/// ```rust
/// use dioxus::prelude::*;
/// use freyr::prelude::*;
///
/// #[component]
/// fn ProductDetails() -> Element {
///     rsx! {
///         TabsPrimary {
///             tabs_names: vec!["Materials".into(), "Care".into()],
///             custom_texts: vec![
///                 rsx! { p { strong { "Fabric: " } "Pure linen" } },
///                 rsx! { ul { li { "Wash at 30°C." } li { "Air dry." } } },
///             ],
///             custom_color: TabsColor::Custom("#23576b"),
///         }
///     }
/// }
/// ```
#[component]
pub fn TabsPrimary(props: TabsProps) -> Element {
    let style = match props.custom_color {
        Some(TabsColor::Black) => "--tab-accent:#15191e".into(),
        Some(TabsColor::Light) => "--tab-accent:#fafafa".into(),
        Some(TabsColor::Custom(color)) => format!("--tab-accent:{color}"),
        _ => String::new(),
    };
    rsx! {
        TabList {
            names: props.tabs_names,
            panels: props.custom_texts.unwrap_or_default(),
            class: "tabs-container",
            style,
        }
    }
}

/// Displays segmented tabs with the same keyboard controls as [`TabsPrimary`]. Appearance props
/// apply to this instance. `tabs_header_class` adds CSS or Tailwind classes to each tab button.
///
/// # Props
///
/// | Prop | Rust type | Required or default | Use |
/// | --- | --- | --- | --- |
/// | `tabs_names` | `Vec<String>` | Required | Tab button labels in display order. |
/// | `custom_texts` | `Option<Vec<Element>>` | `None` | Panel contents paired with the labels by index. Missing entries leave an empty panel. |
/// | `tab_max_width` | `Option<String>` | `100%` | Maximum width of the tab group. |
/// | `tab_header_hover` | `Option<String>` | `#dde8e9` | Background of a hovered inactive tab. |
/// | `tabs_header_class` | `Option<String>` | `None` | Adds classes to every tab button. |
/// | `header_bg_color` | `Option<String>` | `#edf2f2` | Background of the tab strip. |
/// | `header_text_color` | `Option<String>` | `#3a5059` | Inactive tab text color. |
/// | `active_bg_color` | `Option<String>` | `white` | Selected tab background. |
/// | `active_text_color` | `Option<String>` | `#194757` | Selected tab text color. |
/// | `tab_radius` | `Option<String>` | `Theme radii` | Corner radius of the strip (default .75rem) and buttons (default .6rem). |
/// | `tab_shadow` | `Option<String>` | `none` | CSS box shadow on the tab strip. |
///
/// # Example
///
/// ```rust
/// use dioxus::prelude::*;
/// use freyr::prelude::*;
///
/// #[component]
/// fn DeliveryOptions() -> Element {
///     rsx! {
///         TabsSecondary {
///             tabs_names: vec!["Delivery".into(), "Pickup".into()],
///             custom_texts: vec![
///                 rsx! { p { "Standard delivery takes two days." } },
///                 rsx! { p { "Collect at the studio after 10 am." } },
///             ],
///             active_bg_color: "#23576b",
///             active_text_color: "white",
///             tab_radius: "0.5rem",
///         }
///     }
/// }
/// ```
#[component]
pub fn TabsSecondary(props: TabsSecondaryProps) -> Element {
    let settings = [
        ("--tab-max-width", props.tab_max_width),
        ("--tab-header-hover", props.tab_header_hover),
        ("--tab-header-bg", props.header_bg_color),
        ("--tab-header-text", props.header_text_color),
        ("--tab-active-bg", props.active_bg_color),
        ("--tab-active-text", props.active_text_color),
        ("--tab-radius", props.tab_radius),
        ("--tab-shadow", props.tab_shadow),
    ];
    let style = settings
        .into_iter()
        .filter_map(|(name, value)| value.map(|v| format!("{name}:{v};")))
        .collect::<String>();
    rsx! {
        TabList {
            names: props.tabs_names,
            panels: props.custom_texts.unwrap_or_default(),
            class: "tabs",
            header_class: props.tabs_header_class.unwrap_or_default(),
            style,
        }
    }
}

#[component]
fn TabList(
    names: Vec<String>,
    panels: Vec<Element>,
    class: String,
    style: String,
    #[props(default)] header_class: String,
) -> Element {
    let mut selected = use_signal(|| 0usize);
    let len = names.len();
    let active = selected().min(len.saturating_sub(1));
    static NEXT_GROUP: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
    let group = use_hook(|| NEXT_GROUP.fetch_add(1, std::sync::atomic::Ordering::Relaxed));
    rsx! {
        style { "{TABS_STYLES}" }
        if len > 0 {
            div { class: "freyr-tabs {class}", style,
                div {
                    class: "tabs-navigation",
                    role: "tablist",
                    aria_label: "Tabs",
                    for (i, name) in names.iter().enumerate() {
                        button {
                            r#type: "button",
                            role: "tab",
                            class: "tab-item {header_class}",
                            id: "freyr-tab-{group}-{i}",
                            aria_selected: i == active,
                            aria_controls: "freyr-panel-{group}-{i}",
                            tabindex: if i == active { "0" } else { "-1" },
                            onclick: move |_| selected.set(i),
                            onkeydown: move |event| {
                                let next = match event.key() {
                                    Key::Named(NamedKey::ArrowRight) => (i + 1) % len,
                                    Key::Named(NamedKey::ArrowLeft) => (i + len - 1) % len,
                                    Key::Named(NamedKey::Home) => 0,
                                    Key::Named(NamedKey::End) => len - 1,
                                    _ => return,
                                };
                                event.prevent_default();
                                selected.set(next);
                                document::eval(
                                    &format!("document.getElementById('freyr-tab-{group}-{next}')?.focus()"),
                                );
                            },
                            "{name}"
                        }
                    }
                }
                for i in 0..len {
                    div {
                        role: "tabpanel",
                        class: "tab-content",
                        hidden: i != active,
                        tabindex: "0",
                        id: "freyr-panel-{group}-{i}",
                        aria_labelledby: "freyr-tab-{group}-{i}",
                        if i == active {
                            {panels.get(i).cloned()}
                        }
                    }
                }
            }
        }
    }
}
