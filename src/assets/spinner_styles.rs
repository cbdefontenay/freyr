pub const SPINNER_STYLES: &str = r#"
@layer base {
    @keyframes freyr-spin {
        to { transform: rotate(1turn); }
    }

    .custom-spinner {
        animation: freyr-spin var(--freyr-spinner-duration, 1s) linear infinite;
    }

    @media (prefers-reduced-motion: reduce) {
        .custom-spinner { animation-duration: calc(4 * var(--freyr-spinner-duration, 1s)); }
    }
}
"#;
