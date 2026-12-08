pub const CAROUSEL_STYLES: &str = r#"
@layer base {
.carousel-container { width:100%; min-width:0; overflow:hidden; background:#142c39; color:white; border-radius:1rem }
.carousel-image { display:block; width:100%; aspect-ratio:16/9; object-fit:cover }
.carousel-controls { display:flex; flex-wrap:wrap; justify-content:center; align-items:center; gap:.2rem; padding:.35rem }
.carousel-controls button { display:grid; place-items:center; min-width:2.5rem; min-height:2.5rem; background:transparent; color:inherit; border:0; border-radius:.6rem; font:inherit; cursor:pointer }
.carousel-dot span { width:.6rem; height:.6rem; border-radius:50%; background:currentColor }
.carousel-dot[aria-current=true] { background:#356074 }
.carousel-controls button:focus-visible { outline:2px solid currentColor; outline-offset:-3px }
}
"#;
