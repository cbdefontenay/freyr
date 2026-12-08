pub const ACCORDION_STYLES: &str = r#"
@layer base {
    .accordion, .accordion-left {
        width: min(100%, var(--accordion-width, 44rem));
        box-sizing: border-box;
        border: 1px solid var(--accordion-border, #cbd9d7);
        border-radius: var(--border-radius, .875rem);
        background: var(--accordion-surface, white);
        color: #233d40;
        box-shadow: var(--box-shadow, 0 2px 6px #183b400a);
        overflow-wrap: anywhere;
    }

    .accordion-button, .accordion-left-header {
        display: flex;
        align-items: center;
        gap: .875rem;
        width: 100%;
        min-height: 3.25rem;
        box-sizing: border-box;
        padding: .8rem clamp(.875rem, 3vw, 1.25rem);
        border: 0;
        border-radius: inherit;
        text-align: start;
        font: inherit;
        font-weight: 600;
        cursor: pointer;
    }
    .accordion-wrapper-default {
        justify-content: space-between;
        background: var(--header-background-color, #f8faf9);
        color: var(--title-color, #183b40);
    }
    .accordion-wrapper-default[aria-expanded=true], .accordion-left-header {
        background: var(--header-background-color, #eef5f3);
    }
    .accordion-button[aria-expanded=true], .accordion-left-header[aria-expanded=true] {
        border-end-start-radius: 0;
        border-end-end-radius: 0;
    }
    .accordion-button:focus-visible, .accordion-left-header:focus-visible {
        outline: 2px solid #197287;
        outline-offset: -4px;
    }
    .accordion-button .icon-wrapper {
        display: grid;
        place-items: center;
        flex: none;
        width: 1.65rem;
        height: 1.65rem;
        border-radius: 50%;
        background: var(--accordion-icon-bg, #325b60);
    }
    .accordion-left-icon { flex: none; transition: transform 160ms ease; }
    .accordion-left-icon.open { transform: rotate(90deg); }
    .accordion-left-title {
        color: var(--title-color, #183b40);
        font-size: var(--title-font-size, 1rem);
        font-weight: var(--title-font-weight, 600);
    }
    .accordion-content-default, .accordion-left-content.open {
        padding: var(--content-padding, 1rem 1.25rem);
        border-block-start: 1px solid var(--accordion-border, #cbd9d7);
        line-height: 1.6;
    }
    .accordion-content-default > :first-child, .accordion-left-content > :first-child { margin-block-start: 0; }
    .accordion-content-default > :last-child, .accordion-left-content > :last-child { margin-block-end: 0; }
    .accordion-content-default p + p { margin-block-start: .625rem; }
    .accordion-left-content.open { max-height: var(--accordion-open-max-height, none); overflow: auto; }
    @media (hover: hover) {
        .accordion-wrapper-default:hover, .accordion-left-header:hover {
            box-shadow: inset 0 0 0 100vmax #174f5709;
        }
    }
    @media (prefers-reduced-motion: reduce) {
        .accordion-left-icon { transition: none; }
    }
}
"#;
