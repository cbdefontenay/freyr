# Freyr UI web Components Library for Dioxus.

## Why the name Freyr?

Freyr is the norse god of fertility and prosperity and is known for his beauty. Your Dioxus app should also be as beautiful as the god Freyr is.

## Documentation:

#### See the documentation at this link to see how to implement all components in your web app: [freyr doc](https://docs.rs/freyr/latest/freyr/)
#### If you wanna see a showcase of the UI components, please go to that website: [freyr showcase](https://freyr-doc.onrender.com/). 
Find the GitHub repo here: [freyr doc repo](https://github.com/cbdefontenay/freyr-doc).
> _Please note that the showcase website is still under development and may improve over time._

## **First**:
```bash
cargo add freyr
```

This crate provides a set of customizable UI components for use in Dioxus projects.
It allows developers to easily integrate and style components such as navbars and buttons,
with flexible configuration options for color schemes, layouts, and responsiveness.

> ### **Warning:**
> Some components may change a bit, so keep that in mind, but overall they work just fine.
> **Freyr was created out of fun to help me reuse the components I had already used in other project, while I was learning _Rust_ and Dioxus. So I also hope it's going to help you too.**

## Components in the local web gallery

This checkout targets Dioxus 0.8.0-alpha.4. The sibling `freyr-test` app depends on Freyr by path, so edits to this crate appear in the gallery. From this repository, run:

```sh
cd ../freyr-test
dx serve --platform web
```

Use the matching Dioxus CLI (0.8.0-alpha.4). The gallery includes all 19 variants, plus separate card examples for default styling, plain CSS and Tailwind CSS.

| Family | Components | What to try |
| --- | --- | --- |
| Carousel | `CarouselSimple`, `CarouselWithNumbers`, `CarouselWithTimer` | Select slides in one gallery, then pause and resume the timed gallery. |
| Tabs | `TabsPrimary`, `TabsSecondary` | Focus a tab and use Left, Right, Home or End. Each group maintains its own selection. |
| Navigation | `Navbar`, `NavbarWithLogo`, `NavbarDropdown`, `NavbarDropdownButtons` | Narrow the navbar container to 38rem or less to reveal the menu button. |
| Accordion | `Accordion`, `AccordionCustom`, `AccordionLeft` | Activate the header to expand text or rich content. |
| Buttons | `BasicButton`, `EventButton` | Follow a router link or trigger a callback. Both default to the Freyr color. |
| Dropdown | `DropdownMenu`, `DropdownMenuButton` | Select a link or action to close its menu. |
| Dialog | `Dialog` | Open with a boolean signal, then close using either button or Escape with focus inside. |
| Card | `FreyrCard` | Compare the default surface, optional shadow and custom classes. |
| Spinner | `Spinner` | Set `duration_ms: 500` for two turns per second or `duration_ms: 2000` for one turn every two seconds. The default is 1000 ms. Reduced motion multiplies the duration by four. |

### A product page with a gallery, tabs and a size guide

Place two photos at `assets/front.jpg` and `assets/pocket.jpg` in your Dioxus web app, then use the following as `src/main.rs`. The numbered buttons select a photo. The tabs switch between fabric and care details, and the size guide opens and closes through a signal.

```rust
use dioxus::prelude::*;
use freyr::prelude::*;

fn main() {
    dioxus::launch(App);
}

#[component]
fn App() -> Element {
    let photos = vec![
        CarouselItem::new(asset!("/assets/front.jpg"), "Front of the linen jacket".into()),
        CarouselItem::new(asset!("/assets/pocket.jpg"), "Pocket stitching in detail".into()),
    ];
    let panels = vec![
        rsx! { p { strong { "Fabric: " } "Pure linen, woven in Belgium." } },
        rsx! { Accordion {
            title: "Washing instructions",
            accordion_text: "Wash at 30°C and air dry.",
            optional_text: "Use a cool iron while the fabric is still slightly damp.",
        } },
    ];
    let mut size_guide = use_signal(|| false);

    rsx! {
        main {
            FreyrCard { class: "product-card", has_shadow: true,
                h1 { "Linen jacket" }
                CarouselWithNumbers { items: photos, class: "product-gallery" }
                TabsPrimary {
                    tabs_names: vec!["Materials".into(), "Care".into()],
                    custom_texts: panels,
                    custom_color: TabsColor::Custom("#23576b"),
                }
                EventButton { label: "Size guide", onclick: move |_| size_guide.set(true) }
            }
            Dialog {
                show_modal: size_guide,
                dialog_content: rsx! {
                    h2 { "Size guide" }
                    p { "Size M fits a chest circumference of 96–101 cm." }
                },
                close_button_label: "Back to jacket",
            }
        }
    }
}
```

<details>
<summary>FreyrCard props</summary>

| Prop | Rust type | Required or default | Use |
| --- | --- | --- | --- |
| `children` | `Element` | Required | Card body, written between the component braces. |
| `has_shadow` | `bool` | `false` | Enables the card shadow. |
| `class` | `Option<String>` | `None` | Adds CSS or Tailwind classes to the card. |

</details>

<details>
<summary>CarouselWithNumbers props</summary>

| Prop | Rust type | Required or default | Use |
| --- | --- | --- | --- |
| `items` | `Vec<CarouselItem>` | Required | Slides in display order. Each item takes an image asset and alternative text. |
| `alt` | `Vec<CarouselItem>` | `Empty list` | Overrides alternative text by slide index. Missing entries use the corresponding item’s text. |
| `class` | `Option<String>` | `None` | Adds CSS classes to the carousel container. |

</details>

<details>
<summary>TabsPrimary props</summary>

| Prop | Rust type | Required or default | Use |
| --- | --- | --- | --- |
| `tabs_names` | `Vec<String>` | Required | Tab button labels in display order. |
| `custom_texts` | `Option<Vec<Element>>` | `None` | Panel contents paired with the labels by index. Missing entries leave an empty panel. |
| `custom_color` | `Option<TabsColor>` | `Freyr accent` | Color of the active tab. Use `TabsColor::Custom` for a CSS color. |

</details>

<details>
<summary>Accordion props</summary>

| Prop | Rust type | Required or default | Use |
| --- | --- | --- | --- |
| `title` | `String` | Required | Text on the toggle button. |
| `accordion_text` | `String` | Required | First paragraph in the expanded panel. |
| `optional_text` | `Option<String>` | `None` | Second paragraph below the main text. |
| `icon_color` | `AccordionIconColor` | `Light` | Stroke color of the plus and minus icons. |
| `class` | `Option<String>` | `accordion` | Replaces the default outer container class. |
| `title_class` | `Option<String>` | `title-wrapper-default` | Replaces the default class on the title text. |
| `accordion_wrapper` | `Option<String>` | `accordion-wrapper-default` | Replaces the default appearance class on the header button. |
| `accordion_content` | `Option<String>` | `accordion-content-default open-default` | Replaces the default appearance classes on the expanded panel. |

</details>

<details>
<summary>EventButton props</summary>

| Prop | Rust type | Required or default | Use |
| --- | --- | --- | --- |
| `label` | `String` | Required | Visible button or link text. |
| `color` | `ButtonColor` | `Freyr` | Selects the button color scheme. |
| `onclick` | `EventHandler<MouseEvent>` | Required | Callback invoked when the button is activated. |

</details>

<details>
<summary>Dialog props</summary>

| Prop | Rust type | Required or default | Use |
| --- | --- | --- | --- |
| `show_modal` | `Signal<bool>` | Required | Set to true to show the dialog. Closing it resets the same signal. |
| `dialog_content` | `Option<Element>` | `Placeholder text` | Body of the dialog, supplied with `rsx!`. |
| `wrap_class` | `String` | `Empty string` | Nonempty classes replace the default `dialog-wrap` class. |
| `close_button_class` | `Option<String>` | `dialog-close-button` | Replacement classes for the footer button. |
| `close_button_label` | `Option<String>` | `Close` | Visible text on the footer button. |
| `cross_svg_class` | `Option<String>` | `dialog-cross-svg` | Replacement classes for the close icon. |

</details>

Freyr supplies the default styles. To tailor this example with plain CSS, put these rules in your app stylesheet:

```css
.product-card {
    max-width: 42rem;
    margin-inline: auto;
    padding: clamp(1rem, 3vw, 2rem);
}
.product-gallery .carousel-image {
    aspect-ratio: 4 / 3;
    object-fit: contain;
}
```

With Tailwind CSS v4, the corresponding card classes are `mx-auto max-w-2xl p-4 md:p-8`. On the carousel, use `[&_.carousel-image]:aspect-[4/3] [&_.carousel-image]:object-contain`. Keep utility names as complete strings in files scanned by Tailwind.

### Reusing the icons

Import `Icon` and `IconName` from `freyr::svg`. The icon inherits the text color by default. Give the enclosing control a label, especially when it contains only an icon.

```rust
use dioxus::prelude::*;
use freyr::svg::{Icon, IconName};

#[component]
fn HelpToggle() -> Element {
    let mut open = use_signal(|| false);
    rsx! {
        button {
            r#type: "button", aria_expanded: open(), onclick: move |_| open.toggle(),
            "Sizing help"
            Icon { name: if open() { IconName::Minus } else { IconName::Plus }, size: 16 }
        }
        if open() { p { "Measure around the widest part of your chest." } }
    }
}
```

<details>
<summary>Icon props</summary>

| Prop | Rust type | Required or default | Use |
| --- | --- | --- | --- |
| `name` | `IconName` | Required | Shape to draw, for example `IconName::ChevronUp`. |
| `size` | `u16` | `24` | Width and height in pixels. |
| `color` | `String` | `currentColor` | SVG stroke color. By default it inherits the surrounding text color. |
| `class` | `String` | `Empty string` | Classes applied to the SVG. |

</details>

The local gallery keeps its illustrations in `freyr-test/assets/svg/`. Its `src/svg.rs` exports the Dioxus assets as `FJORD`, `DUNE`, `MOUSSE` and `HEADER`.


### Language switching in a routed app

This layout assumes your app already defines its router, initializes dioxus-i18n, and provides translation keys for the navigation labels. Each menu action selects a locale.

 ```rust
use dioxus::prelude::*;
use freyr::prelude::*;

#[component]
pub fn Navigation() -> Element {
    let mut i18n = i18n();

    let change_to_english = move |_| i18n.set_language(langid!("en-US"));
    let change_to_french = move |_| i18n.set_language(langid!("fr-FR"));

    let dropdown_items = vec!["English".to_string(), "Français".to_string()];

    let onclick_handlers: Vec<EventHandler<MouseEvent>> = vec![
        EventHandler::new(change_to_english),
        EventHandler::new(change_to_french),
    ];

    let config_dropdown = DropdownButtonConfig {
        title: t!("languages"),
        labels: dropdown_items,
        onclick: onclick_handlers,
        background_color: DropdownColorScheme::Dark,
        title_color: DropdownTitleColor::Light,
        labels_color: DropdownLabelsColor::Light,
        hover_color: DropdownHoverColor::Custom("#03346E"),
    };

    let navbar_config = NavbarConfig {
        background_color: ColorScheme::Freyr,
        nav_header: Some(String::from("Freyr")),
        orientation: Some(Orientation::Center),
        header_color: HeaderColor::Light,
        nav_items: vec![
            "Home".to_string(),
            t!("about"),
            "Contact".to_string(),
        ],
        nav_links: vec![
            "/".to_string(),
            "/about".to_string(),
            "/contact".to_string(),
        ],
        nav_item_color: NavItemsColor::Light,
        icon_color: IconColor::White,
    };


    rsx! {
        NavbarDropdownButtons { navbar_config, config_dropdown }
        Outlet::<Route> {}
    }
}
 ```

<details>
<summary>NavbarDropdownButtons props</summary>

| Prop | Rust type | Required or default | Use |
| --- | --- | --- | --- |
| `navbar_config` | `NavbarConfig` | Required | Sets the header, navigation links, alignment and colors. |
| `config_dropdown` | `DropdownButtonConfig` | Required | Defines the trigger, action labels, matching click handlers and menu colors. |

**Fields of `NavbarConfig`**

Supply every field in a Rust struct literal. For an optional field, pass `None` to use the behavior shown below.

| Field | Rust type | Required or default | Use |
| --- | --- | --- | --- |
| `nav_header` | `Option<String>` | `None hides header` | Brand text linked to the home page. |
| `header_color` | `HeaderColor` | Required | Brand text color. |
| `nav_items` | `Vec<String>` | Required | Link labels in display order. |
| `nav_links` | `Vec<String>` | Required | Destinations paired with labels by index. Supply one per label. |
| `orientation` | `Option<Orientation>` | `Right when None` | Alignment of the navigation links. |
| `background_color` | `ColorScheme` | Required | Navigation bar background. |
| `nav_item_color` | `NavItemsColor` | Required | Link text color. |
| `icon_color` | `IconColor` | Required | Color of the mobile menu and close icons. |

**Fields of `DropdownButtonConfig`**

Supply every field in a Rust struct literal. For an optional field, pass `None` to use the behavior shown below.

| Field | Rust type | Required or default | Use |
| --- | --- | --- | --- |
| `title` | `String` | Required | Text on the menu trigger. |
| `labels` | `Vec<String>` | Required | Visible action labels. |
| `onclick` | `Vec<EventHandler<MouseEvent>>` | Required | One handler per label in matching order. |
| `background_color` | `DropdownColorScheme` | Required | Background of the trigger and menu. |
| `title_color` | `DropdownTitleColor` | Required | Trigger text color. |
| `labels_color` | `DropdownLabelsColor` | Required | Menu item text color. |
| `hover_color` | `DropdownHoverColor` | Required | Background color on item hover. |

</details>

## Styling components

Freyr ships its visual defaults in the CSS cascade layer `base`. Plain CSS rules in your app stylesheet and Tailwind CSS v4 utilities can override those defaults. Keep utility names as complete strings in files scanned by Tailwind.

```rust
rsx! {
    FreyrCard { class: "product-card", "Plain CSS" }
    FreyrCard { class: "rounded-none bg-emerald-50 p-6", "Tailwind CSS" }
    div { class: "[&_.tab-item]:rounded-lg [&_.tab-content]:p-6",
        TabsPrimary {
            tabs_names: vec!["Delivery".into(), "Pickup".into()],
            custom_texts: vec![rsx! { "Two working days" }, rsx! { "Today after 10 am" }],
        }
    }
}
```

<details>
<summary>FreyrCard props</summary>

| Prop | Rust type | Required or default | Use |
| --- | --- | --- | --- |
| `children` | `Element` | Required | Card body, written between the component braces. |
| `has_shadow` | `bool` | `false` | Enables the card shadow. |
| `class` | `Option<String>` | `None` | Adds CSS or Tailwind classes to the card. |

</details>

<details>
<summary>TabsPrimary props</summary>

| Prop | Rust type | Required or default | Use |
| --- | --- | --- | --- |
| `tabs_names` | `Vec<String>` | Required | Tab button labels in display order. |
| `custom_texts` | `Option<Vec<Element>>` | `None` | Panel contents paired with the labels by index. Missing entries leave an empty panel. |
| `custom_color` | `Option<TabsColor>` | `Freyr accent` | Color of the active tab. Use `TabsColor::Custom` for a CSS color. |

</details>

A wrapper can target individual elements of any component. For example, use `.product-gallery .carousel-image { aspect-ratio: 4 / 3; }` for a single gallery. The three carousel variants use `.carousel-image`, `.carousel-controls` and `.carousel-dot[aria-current="true"]`. Both tab variants expose `.tabs-navigation`, `.tab-item[aria-selected="true"]` and `.tab-content`.

Pass an image description to `CarouselItem::new`. The optional legacy `alt` list overrides individual descriptions. `CarouselWithTimer` advances every five seconds by default and includes a pause button. Set `timer_seconds: 0` for manual navigation.
