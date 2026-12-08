pub const TABS_STYLES: &str = r#"
@layer base {
.freyr-tabs { min-width:0; max-width:var(--tab-max-width,100%); }
.freyr-tabs .tabs-navigation { display:flex; gap:.3rem; overflow-x:auto; padding:.25rem; border-bottom:1px solid #c9d6db }
.freyr-tabs .tab-item { flex:none; background:none; border:0; border-bottom:2px solid transparent; padding:.65rem .9rem; font:inherit; font-weight:600; color:inherit; cursor:pointer }
.freyr-tabs .tab-item[aria-selected=true] { border-color:currentColor; color:var(--tab-accent,#12687c) }
.freyr-tabs.tabs .tabs-navigation { background:var(--tab-header-bg,#edf2f2); border:0; border-radius:var(--tab-radius,.75rem); box-shadow:var(--tab-shadow,none) }
.freyr-tabs.tabs .tab-item { color:var(--tab-header-text,#3a5059); border-radius:var(--tab-radius,.6rem); border:0 }
.freyr-tabs.tabs .tab-item:hover { background:var(--tab-header-hover,#dde8e9) }
.freyr-tabs.tabs .tab-item[aria-selected=true] { background:var(--tab-active-bg,white); color:var(--tab-active-text,#194757) }
.freyr-tabs .tab-content { padding:1rem .25rem; overflow-wrap:anywhere }
.freyr-tabs .tab-item:focus-visible { outline:2px solid currentColor; outline-offset:-3px }
}
"#;
