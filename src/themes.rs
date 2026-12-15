// SPDX-License-Identifier: GPL-3.0-or-later

#[derive(Debug, Clone, Copy)]
pub struct FlashTheme {
    pub id: &'static str,
    pub name: &'static str,
    pub is_dark: bool,
    pub bg: &'static str,
    pub surface: &'static str,
    pub current_line: &'static str,
    pub fg: &'static str,
    pub muted_fg: &'static str,
    pub accent: &'static str,
    pub accent_fg: &'static str,
    pub selection_bg: &'static str,
    pub selection_fg: &'static str,
    pub border: &'static str,
    pub search_match_bg: &'static str,
    pub search_match_fg: &'static str,
    pub current_match_bg: &'static str,
    pub current_match_fg: &'static str,
    // Syntax highlight palette for GtkSourceView preview & StyleSchemePreview cards
    pub comment: &'static str,
    pub keyword: &'static str,
    pub string: &'static str,
    pub func: &'static str,
    pub type_col: &'static str,
    pub constant: &'static str,
    pub identifier: &'static str,
    pub link: &'static str,
    pub error: &'static str,
}

pub const THEMES: &[FlashTheme] = &[
    FlashTheme {
        id: "flash-grenade",
        name: "Flash Grenade",
        is_dark: false,
        bg: "#FAF9F6",
        surface: "#EDEEF0",
        current_line: "#EFF1F4",
        fg: "#272A30",
        muted_fg: "#727883",
        accent: "#525864",
        accent_fg: "#FFFFFF",
        selection_bg: "#DCE0E6",
        selection_fg: "#1B1E23",
        border: "#CFD4DC",
        search_match_bg: "#DFE3E9",
        search_match_fg: "#1F2329",
        current_match_bg: "#5A616E",
        current_match_fg: "#FFFFFF",
        comment: "#7B828E",
        keyword: "#3B4252",
        string: "#2B7A78",
        func: "#465162",
        type_col: "#5C6675",
        constant: "#6E5A3E",
        identifier: "#353C47",
        link: "#2D6F7A",
        error: "#C0392B",
    },
    FlashTheme {
        id: "one-dark-pro",
        name: "One Dark Pro",
        is_dark: true,
        bg: "#282C34",
        surface: "#21252B",
        current_line: "#2C313C",
        fg: "#ABB2BF",
        muted_fg: "#5C6370",
        accent: "#61AFEF",
        accent_fg: "#181A1F",
        selection_bg: "#3E4451",
        selection_fg: "#ECEFF4",
        border: "#363B46",
        search_match_bg: "#4B5263",
        search_match_fg: "#FFFFFF",
        current_match_bg: "#E5C07B",
        current_match_fg: "#1E2227",
        comment: "#5C6370",
        keyword: "#C678DD",
        string: "#98C379",
        func: "#61AFEF",
        type_col: "#E5C07B",
        constant: "#D19A66",
        identifier: "#E06C75",
        link: "#56B6C2",
        error: "#E06C75",
    },
    FlashTheme {
        id: "dracula",
        name: "Dracula",
        is_dark: true,
        bg: "#282A36",
        surface: "#21222C",
        current_line: "#343746",
        fg: "#F8F8F2",
        muted_fg: "#6272A4",
        accent: "#BD93F9",
        accent_fg: "#191A21",
        selection_bg: "#44475A",
        selection_fg: "#F8F8F2",
        border: "#383B4B",
        search_match_bg: "#6272A4",
        search_match_fg: "#F8F8F2",
        current_match_bg: "#F1FA8C",
        current_match_fg: "#191A21",
        comment: "#6272A4",
        keyword: "#FF79C6",
        string: "#F1FA8C",
        func: "#50FA7B",
        type_col: "#8BE9FD",
        constant: "#BD93F9",
        identifier: "#FFB86C",
        link: "#8BE9FD",
        error: "#FF5555",
    },
    FlashTheme {
        id: "tokyo-night",
        name: "Tokyo Night",
        is_dark: true,
        bg: "#1A1B26",
        surface: "#16161E",
        current_line: "#24283B",
        fg: "#C0CAF5",
        muted_fg: "#565F89",
        accent: "#7AA2F7",
        accent_fg: "#15161E",
        selection_bg: "#33467C",
        selection_fg: "#E0E8FF",
        border: "#292E42",
        search_match_bg: "#3D59A1",
        search_match_fg: "#FFFFFF",
        current_match_bg: "#E0AF68",
        current_match_fg: "#15161E",
        comment: "#565F89",
        keyword: "#BB9AF7",
        string: "#9ECE6A",
        func: "#7AA2F7",
        type_col: "#2AC3DE",
        constant: "#FF9E64",
        identifier: "#F7768E",
        link: "#7DCFFF",
        error: "#F7768E",
    },
    FlashTheme {
        id: "catppuccin-mocha",
        name: "Catppuccin Mocha",
        is_dark: true,
        bg: "#1E1E2E",
        surface: "#181825",
        current_line: "#2A2B3D",
        fg: "#CDD6F4",
        muted_fg: "#6C7086",
        accent: "#CBA6F7",
        accent_fg: "#11111B",
        selection_bg: "#45475A",
        selection_fg: "#CDD6F4",
        border: "#313244",
        search_match_bg: "#585B70",
        search_match_fg: "#CDD6F4",
        current_match_bg: "#F9E2AF",
        current_match_fg: "#11111B",
        comment: "#6C7086",
        keyword: "#CBA6F7",
        string: "#A6E3A1",
        func: "#89B4FA",
        type_col: "#F9E2AF",
        constant: "#FAB387",
        identifier: "#F38BA8",
        link: "#94E2D5",
        error: "#F38BA8",
    },
    FlashTheme {
        id: "github-light",
        name: "GitHub Light",
        is_dark: false,
        bg: "#FFFFFF",
        surface: "#F6F8FA",
        current_line: "#F3F6FA",
        fg: "#24292F",
        muted_fg: "#57606A",
        accent: "#0969DA",
        accent_fg: "#FFFFFF",
        selection_bg: "#DDF4FF",
        selection_fg: "#24292F",
        border: "#D0D7DE",
        search_match_bg: "#FFF8C5",
        search_match_fg: "#24292F",
        current_match_bg: "#FFD33D",
        current_match_fg: "#24292F",
        comment: "#6E7781",
        keyword: "#CF222E",
        string: "#0A3069",
        func: "#8250DF",
        type_col: "#953800",
        constant: "#0550AE",
        identifier: "#116329",
        link: "#0969DA",
        error: "#CF222E",
    },
    FlashTheme {
        id: "github-dark",
        name: "GitHub Dark",
        is_dark: true,
        bg: "#0D1117",
        surface: "#161B22",
        current_line: "#161B22",
        fg: "#E6EDF3",
        muted_fg: "#8B949E",
        accent: "#58A6FF",
        accent_fg: "#0D1117",
        selection_bg: "#264F78",
        selection_fg: "#FFFFFF",
        border: "#30363D",
        search_match_bg: "#3B2E00",
        search_match_fg: "#F0F6FC",
        current_match_bg: "#D29922",
        current_match_fg: "#0D1117",
        comment: "#8B949E",
        keyword: "#FF7B72",
        string: "#A5D6FF",
        func: "#D2A8FF",
        type_col: "#FFA657",
        constant: "#79C0FF",
        identifier: "#7EE787",
        link: "#58A6FF",
        error: "#F85149",
    },
    FlashTheme {
        id: "gruvbox-dark",
        name: "Gruvbox Dark",
        is_dark: true,
        bg: "#282828",
        surface: "#1D2021",
        current_line: "#32302F",
        fg: "#EBDBB2",
        muted_fg: "#928374",
        accent: "#FABD2F",
        accent_fg: "#1D2021",
        selection_bg: "#504945",
        selection_fg: "#FBF1C7",
        border: "#3C3836",
        search_match_bg: "#665C54",
        search_match_fg: "#FBF1C7",
        current_match_bg: "#FABD2F",
        current_match_fg: "#1D2021",
        comment: "#928374",
        keyword: "#FB4934",
        string: "#B8BB26",
        func: "#FABD2F",
        type_col: "#83A598",
        constant: "#D3869B",
        identifier: "#FE8019",
        link: "#8EC07C",
        error: "#FB4934",
    },
    FlashTheme {
        id: "nord",
        name: "Nord",
        is_dark: true,
        bg: "#2E3440",
        surface: "#272C36",
        current_line: "#3B4252",
        fg: "#ECEFF4",
        muted_fg: "#7B88A1",
        accent: "#88C0D0",
        accent_fg: "#2E3440",
        selection_bg: "#434C5E",
        selection_fg: "#ECEFF4",
        border: "#3B4252",
        search_match_bg: "#4C566A",
        search_match_fg: "#ECEFF4",
        current_match_bg: "#EBCB8B",
        current_match_fg: "#2E3440",
        comment: "#616E88",
        keyword: "#81A1C1",
        string: "#A3BE8C",
        func: "#88C0D0",
        type_col: "#8FBCBB",
        constant: "#B48EAD",
        identifier: "#EBCB8B",
        link: "#88C0D0",
        error: "#BF616A",
    },
    FlashTheme {
        id: "monokai-pro",
        name: "Monokai Pro",
        is_dark: true,
        bg: "#2D2A2E",
        surface: "#221F22",
        current_line: "#383539",
        fg: "#FCFCFA",
        muted_fg: "#727072",
        accent: "#FFD866",
        accent_fg: "#221F22",
        selection_bg: "#49464E",
        selection_fg: "#FCFCFA",
        border: "#403E41",
        search_match_bg: "#5B595C",
        search_match_fg: "#FCFCFA",
        current_match_bg: "#FFD866",
        current_match_fg: "#221F22",
        comment: "#727072",
        keyword: "#FF6188",
        string: "#FFD866",
        func: "#A9DC76",
        type_col: "#78DCE8",
        constant: "#AB9DF2",
        identifier: "#FC9867",
        link: "#78DCE8",
        error: "#FF6188",
    },
    FlashTheme {
        id: "solarized-dark",
        name: "Solarized Dark",
        is_dark: true,
        bg: "#002B36",
        surface: "#073642",
        current_line: "#073642",
        fg: "#93A1A1",
        muted_fg: "#657B83",
        accent: "#268BD2",
        accent_fg: "#FDF6E3",
        selection_bg: "#0B4654",
        selection_fg: "#EEE8D5",
        border: "#154652",
        search_match_bg: "#0B4654",
        search_match_fg: "#FDF6E3",
        current_match_bg: "#B58900",
        current_match_fg: "#002B36",
        comment: "#586E75",
        keyword: "#859900",
        string: "#2AA198",
        func: "#268BD2",
        type_col: "#B58900",
        constant: "#CB4B16",
        identifier: "#6C71C4",
        link: "#268BD2",
        error: "#DC322F",
    },
];

pub fn by_id(id: &str) -> &'static FlashTheme {
    THEMES
        .iter()
        .find(|t| t.id.eq_ignore_ascii_case(id) || t.name.eq_ignore_ascii_case(id))
        .unwrap_or(&THEMES[0])
}

#[allow(dead_code)]
pub fn index_of(id: &str) -> u32 {
    THEMES
        .iter()
        .position(|t| t.id.eq_ignore_ascii_case(id))
        .unwrap_or(0) as u32
}

#[allow(dead_code)]
pub fn by_index(idx: u32) -> &'static FlashTheme {
    THEMES.get(idx as usize).unwrap_or(&THEMES[0])
}

pub fn build_css(theme: &FlashTheme) -> String {
    format!(
        r#"
:root {{
  --window-bg-color: {bg};
  --window-fg-color: {fg};
  --view-bg-color: {bg};
  --view-fg-color: {fg};
  --headerbar-bg-color: {surface};
  --headerbar-fg-color: {fg};
  --popover-bg-color: {surface};
  --popover-fg-color: {fg};
  --card-bg-color: {surface};
  --card-fg-color: {fg};
  --accent-bg-color: {accent};
  --accent-color: {accent};
  --accent-fg-color: {accent_fg};
  --border-color: {border};
}}

.flash-topbar {{
  background-color: {bg};
  color: {fg};
}}

.editor {{
  background-color: {bg};
  color: {fg};
}}

.editor-textview,
.editor-textview text {{
  background-color: {bg};
  color: {fg};
  caret-color: {accent};
}}

.editor-textview text selection {{
  background-color: {sel_bg};
  color: {sel_fg};
}}

.editor-textview border.left {{
  background-color: {surface};
  color: {muted};
}}

.vim-status-pill {{
  background-color: {surface};
  color: {fg};
  border: 1px solid {border};
  border-radius: 10px;
  padding: 4px 10px;
  margin: 0 12px 12px 12px;
  box-shadow: 0 2px 8px alpha(#000000, 0.14);
}}

.vim-mode-badge {{
  background-color: {accent};
  color: {accent_fg};
  border-radius: 6px;
  padding: 2px 8px;
  font-weight: 700;
  font-size: 11px;
  letter-spacing: 0.5px;
}}

.vim-command-label {{
  color: {fg};
  font-family: monospace;
  font-size: 12px;
}}

.vim-off-button {{
  color: {muted};
  font-size: 11px;
  min-height: 22px;
  padding: 1px 8px;
}}
"#,
        bg = theme.bg,
        surface = theme.surface,
        fg = theme.fg,
        muted = theme.muted_fg,
        accent = theme.accent,
        accent_fg = theme.accent_fg,
        sel_bg = theme.selection_bg,
        sel_fg = theme.selection_fg,
        border = theme.border,
    )
}

pub fn build_scheme_xml(t: &FlashTheme) -> String {
    let variant = if t.is_dark { "dark" } else { "light" };
    format!(
        r##"<?xml version="1.0" encoding="UTF-8"?>
<style-scheme id="{id}" name="{name}" version="1.0">
  <author>Flash</author>
  <description>{name} theme for Flash</description>
  <metadata>
    <property name="variant">{variant}</property>
    <property name="accent_bg_color">{accent}</property>
    <property name="accent_fg_color">{accent_fg}</property>
    <property name="accent_color">{accent}</property>
    <property name="window_bg_color">{bg}</property>
    <property name="window_fg_color">{fg}</property>
    <property name="headerbar_bg_color">{surface}</property>
    <property name="headerbar_fg_color">{fg}</property>
  </metadata>

  <style name="text" foreground="{fg}" background="{bg}"/>
  <style name="selection" foreground="{sel_fg}" background="{sel_bg}"/>
  <style name="cursor" foreground="{accent}"/>
  <style name="current-line" background="{cur_line}"/>
  <style name="line-numbers" foreground="{muted}" background="{surface}"/>
  <style name="current-line-number" foreground="{accent}" background="{cur_line}" bold="true"/>
  <style name="right-margin" foreground="{border}" background="{border}"/>
  <style name="bracket-match" foreground="{accent_fg}" background="{accent}" bold="true"/>
  <style name="bracket-mismatch" foreground="#FFFFFF" background="{err}" bold="true"/>
  <style name="search-match" foreground="{sm_fg}" background="{sm_bg}"/>
  <style name="current-search-match" foreground="{cm_fg}" background="{cm_bg}"/>

  <style name="def:comment" foreground="{comment}" italic="true"/>
  <style name="def:doc-comment-element" foreground="{func}" italic="true"/>
  <style name="def:shebang" foreground="{comment}" bold="true"/>
  <style name="def:keyword" foreground="{keyword}" bold="true"/>
  <style name="def:statement" foreground="{keyword}" bold="true"/>
  <style name="def:operator" foreground="{keyword}"/>
  <style name="def:preprocessor" foreground="{keyword}"/>
  <style name="def:string" foreground="{string}"/>
  <style name="def:inline-code" foreground="{string}"/>
  <style name="def:preformatted-section" foreground="{string}"/>
  <style name="def:function" foreground="{func}" bold="true"/>
  <style name="def:builtin" foreground="{func}"/>
  <style name="def:type" foreground="{type_col}"/>
  <style name="def:constant" foreground="{constant}"/>
  <style name="def:decimal" foreground="{constant}"/>
  <style name="def:floating-point" foreground="{constant}"/>
  <style name="def:base-n-integer" foreground="{constant}"/>
  <style name="def:boolean" foreground="{constant}" bold="true"/>
  <style name="def:special-constant" foreground="{constant}" bold="true"/>
  <style name="def:special-char" foreground="{link}"/>
  <style name="def:identifier" foreground="{ident}"/>
  <style name="def:variable" foreground="{ident}"/>
  <style name="def:heading" foreground="{accent}" bold="true"/>
  <style name="def:list-marker" foreground="{keyword}" bold="true"/>
  <style name="def:emphasis" foreground="{type_col}" italic="true"/>
  <style name="def:strong-emphasis" foreground="{constant}" bold="true"/>
  <style name="def:link-text" foreground="{func}"/>
  <style name="def:link-symbol" foreground="{keyword}" bold="true"/>
  <style name="def:link-destination" foreground="{link}" italic="true" underline="single"/>
  <style name="def:net-address" foreground="{link}" underline="single"/>
  <style name="def:thematic-break" foreground="{muted}" bold="true"/>
  <style name="def:error" foreground="#FFFFFF" background="{err}"/>
  <style name="def:warning" foreground="{bg}" background="{constant}"/>
  <style name="def:note" foreground="{accent_fg}" background="{accent}" bold="true"/>
</style-scheme>
"##,
        id = t.id,
        name = t.name,
        variant = variant,
        fg = t.fg,
        bg = t.bg,
        cur_line = t.current_line,
        sel_fg = t.selection_fg,
        sel_bg = t.selection_bg,
        accent = t.accent,
        accent_fg = t.accent_fg,
        muted = t.muted_fg,
        surface = t.surface,
        border = t.border,
        sm_fg = t.search_match_fg,
        sm_bg = t.search_match_bg,
        cm_fg = t.current_match_fg,
        cm_bg = t.current_match_bg,
        comment = t.comment,
        keyword = t.keyword,
        string = t.string,
        func = t.func,
        type_col = t.type_col,
        constant = t.constant,
        ident = t.identifier,
        link = t.link,
        err = t.error,
    )
}

/// Write full syntax-highlighted XML schemes to a per-user cache directory and register
/// with GtkSourceStyleSchemeManager so GtkSourceStyleSchemePreview and editor previews
/// always show rich, accurate colors.
pub fn ensure_style_schemes_registered() {
    let dir = gtk::glib::user_cache_dir()
        .join(crate::config::APP_ID)
        .join("styles");
    let _ = std::fs::create_dir_all(&dir);

    for t in THEMES {
        let xml = build_scheme_xml(t);
        let path = dir.join(format!("{}.xml", t.id));
        let _ = std::fs::write(path, xml);
    }

    let manager = sourceview::StyleSchemeManager::default();
    if let Some(dir_str) = dir.to_str() {
        manager.prepend_search_path(dir_str);
    }
    manager.force_rescan();
}
