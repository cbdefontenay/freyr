use crate::{assets::carousel_simple_styles::CAROUSEL_STYLES, CarouselItem};
use dioxus::prelude::*;

/// Displays one image at a time with a button for each slide. The optional `class` is added to
/// `.carousel-container`. Each image uses its item's `image_alt` unless the optional `alt` list
/// supplies an entry at the same index. An empty list renders no carousel, and a single image
/// has no controls.
///
/// # Props
///
/// | Prop | Rust type | Required or default | Use |
/// | --- | --- | --- | --- |
/// | `items` | `Vec<CarouselItem>` | Required | Slides in display order. Each item takes an image asset and alternative text. |
/// | `alt` | `Vec<CarouselItem>` | `Empty list` | Overrides alternative text by slide index. Missing entries use the corresponding item’s text. |
/// | `class` | `Option<String>` | `None` | Adds CSS classes to the carousel container. |
///
/// # Example
///
/// ```rust
/// use dioxus::prelude::*;
/// use freyr::prelude::*;
///
/// #[component]
/// fn ProductGallery(front: Asset, detail: Asset) -> Element {
///     let items = vec![
///         CarouselItem::new(front, "Linen jacket seen from the front".into()),
///         CarouselItem::new(detail, "Detail of the stitched pocket".into()),
///     ];
///
///     rsx! {
///         CarouselSimple { items, class: "product-gallery" }
///     }
/// }
/// ```
#[component]
pub fn CarouselSimple(
    items: Vec<CarouselItem>,
    class: Option<String>,
    #[props(default)] alt: Vec<CarouselItem>,
) -> Element {
    rsx! {
        CarouselView {
            items,
            alt,
            class,
            numbered: false,
            seconds: 0,
        }
    }
}

/// Displays the same responsive images as [`CarouselSimple`] with numbered slide buttons
/// starting at 1.
///
/// # Props
///
/// | Prop | Rust type | Required or default | Use |
/// | --- | --- | --- | --- |
/// | `items` | `Vec<CarouselItem>` | Required | Slides in display order. Each item takes an image asset and alternative text. |
/// | `alt` | `Vec<CarouselItem>` | `Empty list` | Overrides alternative text by slide index. Missing entries use the corresponding item’s text. |
/// | `class` | `Option<String>` | `None` | Adds CSS classes to the carousel container. |
///
/// # Example
///
/// ```rust
/// use dioxus::prelude::*;
/// use freyr::prelude::*;
///
/// #[component]
/// fn ProductGallery(front: Asset, detail: Asset) -> Element {
///     let items = vec![
///         CarouselItem::new(front, "Linen jacket seen from the front".into()),
///         CarouselItem::new(detail, "Detail of the stitched pocket".into()),
///     ];
///
///     rsx! {
///         CarouselWithNumbers { items, class: "product-gallery" }
///     }
/// }
/// ```
#[component]
pub fn CarouselWithNumbers(
    items: Vec<CarouselItem>,
    class: Option<String>,
    #[props(default)] alt: Vec<CarouselItem>,
) -> Element {
    rsx! {
        CarouselView {
            items,
            alt,
            class,
            numbered: true,
            seconds: 0,
        }
    }
}

/// Advances every five seconds on the web. Each instance has its own timer, selected slide and
/// pause button. Set `timer_seconds` to `0` for manual navigation. The timer stops when the
/// component unmounts.
///
/// # Props
///
/// | Prop | Rust type | Required or default | Use |
/// | --- | --- | --- | --- |
/// | `items` | `Vec<CarouselItem>` | Required | Slides in display order. Each item takes an image asset and alternative text. |
/// | `alt` | `Vec<CarouselItem>` | `Empty list` | Overrides alternative text by slide index. Missing entries use the corresponding item’s text. |
/// | `class` | `Option<String>` | `None` | Adds CSS classes to the carousel container. |
/// | `timer_seconds` | `u64` | `5` | Seconds between advances. Set to `0` for manual navigation. |
///
/// # Example
///
/// ```rust
/// use dioxus::prelude::*;
/// use freyr::prelude::*;
///
/// #[component]
/// fn ProductGallery(front: Asset, detail: Asset) -> Element {
///     let items = vec![
///         CarouselItem::new(front, "Linen jacket seen from the front".into()),
///         CarouselItem::new(detail, "Detail of the stitched pocket".into()),
///     ];
///
///     rsx! {
///         CarouselWithTimer { items, timer_seconds: 8, class: "product-gallery" }
///     }
/// }
/// ```
#[component]
pub fn CarouselWithTimer(
    items: Vec<CarouselItem>,
    class: Option<String>,
    #[props(default)] alt: Vec<CarouselItem>,
    #[props(default = 5)] timer_seconds: u64,
) -> Element {
    rsx! {
        CarouselView {
            items,
            alt,
            class,
            numbered: false,
            seconds: timer_seconds,
        }
    }
}

#[component]
fn CarouselView(
    items: Vec<CarouselItem>,
    alt: Vec<CarouselItem>,
    class: Option<String>,
    numbered: bool,
    seconds: u64,
) -> Element {
    let mut index = use_signal(|| 0usize);
    let mut paused = use_signal(|| false);
    let len = items.len();
    let active = index().min(len.saturating_sub(1));
    #[cfg(target_arch = "wasm32")]
    use_resource(use_reactive((&len, &seconds), move |(len, seconds)| {
        let running = !paused() && len > 1 && seconds > 0;
        async move {
            if running {
                let ms = seconds.saturating_mul(1000).min(i32::MAX as u64) as u32;
                loop {
                    gloo_timers::future::TimeoutFuture::new(ms).await;
                    index.with_mut(|i| *i = ((*i).min(len - 1) + 1) % len);
                }
            }
        }
    }));
    let class = class.unwrap_or_default();
    rsx! {
        style { "{CAROUSEL_STYLES}" }
        if let Some(item) = items.get(active) {
            section {
                class: "carousel-container {class}",
                aria_roledescription: "carousel",
                aria_label: "Carousel",
                img {
                    class: "carousel-image",
                    src: "{item.image_url}",
                    alt: "{alt.get(active).unwrap_or(item).image_alt}",
                }
                if len > 1 {
                    div { class: "carousel-controls",
                        for i in 0..len {
                            button {
                                r#type: "button",
                                class: "carousel-dot",
                                aria_label: "Slide {i + 1}",
                                aria_current: if i == active { "true" } else { "false" },
                                onclick: move |_| index.set(i),
                                if numbered {
                                    "{i + 1}"
                                } else {
                                    span {}
                                }
                            }
                        }
                        if seconds > 0 {
                            button {
                                r#type: "button",
                                class: "carousel-play",
                                aria_label: if paused() { "Play" } else { "Pause" },
                                onclick: move |_| paused.toggle(),
                                if paused() {
                                    "▶"
                                } else {
                                    "Ⅱ"
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}
