pub const NAVBAR_STYLES: &str = r#"
@layer base {
.freyr-navigation { container-type:inline-size; min-width:0; position:relative }
.freyr-navigation:focus-within { z-index:2 }
.freyr-navigation .navbar { background:var(--freyr-nav-bg); display:flex; align-items:center; gap:1rem; padding:.75rem 1rem; position:relative; border-radius:.6rem }
.freyr-navigation .nav-div,.freyr-navigation .menu-items { display:flex; align-items:center; gap:.4rem }
.freyr-navigation .nav-header-wrapper { color:var(--freyr-nav-text); font-size:1.25rem; font-weight:650 }
.freyr-navigation a { color:inherit; text-decoration:none }
.freyr-navigation .nav-logo { display:block; width:auto; max-width:7rem; height:2.5rem; object-fit:contain }
.freyr-navigation .menu { flex:1; min-width:0; background:var(--freyr-nav-bg) }
.freyr-navigation .menu-items { flex-wrap:wrap }
.freyr-navigation .menu-items.center { justify-content:center }
.freyr-navigation .menu-items.right { justify-content:flex-end }
.freyr-navigation .menu-item { color:var(--freyr-nav-text); padding:.55rem .75rem; overflow-wrap:anywhere }
.freyr-navigation .menu-item:hover { text-decoration:underline }
.freyr-navigation .hamburger { display:none; cursor:pointer; padding:.25rem; background:transparent; border:0 }
@container (max-width:38rem) {
    .freyr-navigation .navbar { display:block }
    .freyr-navigation .nav-div { justify-content:space-between }
    .freyr-navigation .hamburger { display:grid; margin-left:auto }
    .freyr-navigation .menu { display:none }
    .freyr-navigation .menu.open { display:block; margin-top:.5rem }
    .freyr-navigation .menu-items { align-items:stretch; flex-direction:column }
    .freyr-navigation .dropdown-content { position:static; width:100% }
}
}
"#;
