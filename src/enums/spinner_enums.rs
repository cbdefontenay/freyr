use dioxus::prelude::*;

#[derive(Props, PartialEq, Clone)]
pub struct SpinnerProps {
    /// Milliseconds per turn. Reduced motion multiplies this duration by four.
    /// Set to zero for a stationary indicator.
    #[props(default = 1000)]
    pub duration_ms: u32,
    pub height: Option<String>,
    pub width: Option<String>,
    pub spinner_color: Option<String>,
    pub spinner_bg_color: Option<String>,
}
