//! Shared palette, typography, icons, and base widgets.
//!
//! Inter provides real font weights, and Lucide provides a consistent icon set.
//! All colors use [`Palette`] so light, dark, and album-art-tinted themes stay
//! consistent.

use crate::i18n::{Locale, gettext};
use egui::epaint::Shadow;
use egui::{Color32, CornerRadius, Response, Sense, Stroke, Vec2};
use std::borrow::Cow;

/// A palette file from the themes directory.
pub type CustomTheme = fastframe_theme::CustomTheme<Palette>;
/// The palette files, and the Omarchy palette where the desktop has one.
pub type Catalog = fastframe_theme::Catalog<Palette>;

#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Palette {
    pub dark: bool,
    pub window: Color32,
    pub panel: Color32,
    pub surface: Color32,
    pub surface_hover: Color32,
    pub surface_active: Color32,
    pub outline: Color32,
    pub text: Color32,
    pub secondary: Color32,
    pub dim: Color32,
    pub accent: Color32,
    pub accent_hover: Color32,
    pub on_accent: Color32,
    pub danger: Color32,
    pub warning: Color32,
    pub overlay: Color32,
    pub shadow: Color32,
    /// The colour a page's header fades from when album art does not tint
    /// it; its alpha is the strength. Transparent leaves the plain window.
    #[serde(default)]
    pub tint: Color32,
}

impl Palette {
    /// Monochrome dark, on a 12-step neutral: the ground (sidebar, queue,
    /// player bar) sits below ink-1 and the page floats one step up on it.
    /// The primary is ink-12 with ink-1 on it; hue is left to status.
    pub fn dark() -> Self {
        Self {
            dark: true,
            window: Color32::from_rgb(0x11, 0x11, 0x11),
            panel: Color32::from_rgb(0x0a, 0x0a, 0x0a),
            surface: Color32::from_rgb(0x22, 0x22, 0x22),
            surface_hover: Color32::from_rgb(0x2a, 0x2a, 0x2a),
            surface_active: Color32::from_rgb(0x31, 0x31, 0x31),
            outline: Color32::from_rgb(0x26, 0x26, 0x26),
            text: Color32::from_rgb(0xed, 0xed, 0xed),
            secondary: Color32::from_rgb(0xa3, 0xa3, 0xa3),
            dim: Color32::from_rgb(0x7b, 0x7b, 0x7b),
            accent: Color32::from_rgb(0xed, 0xed, 0xed),
            accent_hover: Color32::from_rgb(0xdb, 0xdb, 0xdb),
            on_accent: Color32::from_rgb(0x0a, 0x0a, 0x0a),
            danger: Color32::from_rgb(0xff, 0x95, 0x92),
            warning: Color32::from_rgb(0xff, 0xca, 0x16),
            overlay: Color32::from_rgb(0x19, 0x19, 0x19),
            shadow: Color32::from_black_alpha(128),
            tint: Color32::TRANSPARENT,
        }
    }

    /// Monochrome light: an ink-2 ground with the page white on it.
    pub fn light() -> Self {
        Self {
            dark: false,
            window: Color32::from_rgb(0xff, 0xff, 0xff),
            panel: Color32::from_rgb(0xf9, 0xf9, 0xf9),
            surface: Color32::from_rgb(0xf0, 0xf0, 0xf0),
            surface_hover: Color32::from_rgb(0xe8, 0xe8, 0xe8),
            surface_active: Color32::from_rgb(0xe0, 0xe0, 0xe0),
            outline: Color32::from_rgb(0xe0, 0xe0, 0xe0),
            text: Color32::from_rgb(0x20, 0x20, 0x20),
            secondary: Color32::from_rgb(0x64, 0x64, 0x64),
            dim: Color32::from_rgb(0x83, 0x83, 0x83),
            accent: Color32::from_rgb(0x20, 0x20, 0x20),
            accent_hover: Color32::from_rgb(0x33, 0x33, 0x33),
            on_accent: Color32::from_rgb(0xfc, 0xfc, 0xfc),
            danger: Color32::from_rgb(0xce, 0x2c, 0x31),
            warning: Color32::from_rgb(0xab, 0x64, 0x00),
            overlay: Color32::from_rgb(0xff, 0xff, 0xff),
            shadow: Color32::from_black_alpha(40),
            tint: Color32::TRANSPARENT,
        }
    }

    /// A colour derived from album art, softened so it can sit behind text.
    pub fn tint_from_art(&self, rgb: [u8; 3]) -> Color32 {
        let [r, g, b] = rgb.map(|c| c as f32 / 255.0);
        let max = r.max(g).max(b);
        let min = r.min(g).min(b);
        let lightness = (max + min) / 2.0;
        let target = if self.dark { 0.30 } else { 0.72 };
        let (r, g, b) = if lightness < 0.01 {
            (target, target, target)
        } else {
            let scale = target / lightness;
            (
                (r * scale).min(1.0),
                (g * scale).min(1.0),
                (b * scale).min(1.0),
            )
        };
        Color32::from_rgb((r * 255.0) as u8, (g * 255.0) as u8, (b * 255.0) as u8)
    }
}

impl fastframe_theme::Palette for Palette {
    fn base(base: fastframe_theme::Base) -> Self {
        match base {
            fastframe_theme::Base::Dark => Self::dark(),
            fastframe_theme::Base::Light => Self::light(),
        }
    }

    fn set(&mut self, name: &str, color: Color32) -> bool {
        match name {
            "window" => self.window = color,
            "panel" => self.panel = color,
            "surface" => self.surface = color,
            "surface_hover" => self.surface_hover = color,
            "surface_active" => self.surface_active = color,
            "outline" => self.outline = color,
            "text" => self.text = color,
            "secondary" => self.secondary = color,
            "dim" => self.dim = color,
            "accent" => self.accent = color,
            "accent_hover" => self.accent_hover = color,
            "on_accent" => self.on_accent = color,
            "danger" => self.danger = color,
            "warning" => self.warning = color,
            "overlay" => self.overlay = color,
            "shadow" => self.shadow = color,
            "tint" => self.tint = color,
            _ => return false,
        }
        true
    }

    /// Menus, tooltips and dialogs follow a file's window when it leaves
    /// `overlay` out, as Omarchy's template and the shared palettes do:
    /// otherwise they kept Spotifast's own blue-grey on every other theme.
    /// The proportions are the built-in palettes': a step above the window
    /// toward the text in dark ones, the panel in light ones.
    fn derive(&mut self, given: &std::collections::BTreeSet<&str>) {
        if given.contains("overlay") || !given.contains("window") {
            return;
        }
        self.overlay = if self.dark {
            self.window.lerp_to_gamma(self.text, 0.08)
        } else {
            self.panel
        };
    }
}

impl fastframe_theme::PaletteBase for Palette {
    fn palette_base(&self) -> fastframe_theme::Base {
        fastframe_theme::Base::from_dark(self.dark)
    }
}

/// The palettes Follow system shows in light and dark mode.
pub type ThemePair = fastframe_theme::Pair<Palette>;

/// Adds the desktop's palettes to a normal launch: the eight shared palettes,
/// installed into the themes folder as files on the first launch, and
/// Omarchy's on Linux, with the packaged template and hook installed for the
/// user.
pub fn enable_desktop_themes(catalog: &mut Catalog) {
    catalog.enable_desktop_themes(fastframe_theme::DesktopThemes {
        slug: "spotifast",
        omarchy_template: include_str!("../contrib/omarchy/spotifast.json.tpl"),
        // The first template blended every shade from the background and
        // foreground; an unchanged copy of it is upgraded to Omarchy's own
        // semantic shades.
        omarchy_previous_templates: &[include_str!("omarchy_template_v1.json.tpl")],
        presets: true,
    });
}

/// The status line under the Theme setting, empty when all is well.
pub fn catalog_detail(
    catalog: &Catalog,
    locale: Locale,
    selected: Option<&str>,
) -> Cow<'static, str> {
    status_detail(catalog.status(selected), locale)
}

/// The status line under a Follow system light or dark theme setting.
pub fn pair_detail(
    catalog: &Catalog,
    locale: Locale,
    pair: &ThemePair,
    base: fastframe_theme::Base,
) -> Cow<'static, str> {
    status_detail(pair.status(base, catalog), locale)
}

fn status_detail(status: Option<fastframe_theme::Status>, locale: Locale) -> Cow<'static, str> {
    use fastframe_theme::{Problem, Status};
    let Some(status) = status else {
        return Cow::Borrowed("");
    };
    match status {
        Status::Loading => gettext(locale, "Loading local themes…"),
        Status::SelectedUnavailable => gettext(
            locale,
            "The selected theme is unavailable. Keeping the last usable appearance. See the log for details.",
        ),
        Status::Problem(Problem::Unreadable) => gettext(
            locale,
            "The themes folder could not be read. See the log for details.",
        ),
        Status::Problem(Problem::TooManyEntries) => gettext(
            locale,
            "The themes folder has more than 512 entries. Keep fewer files there to list the custom palettes.",
        ),
        Status::Problem(Problem::TooManyThemes) => gettext(
            locale,
            "Only 128 custom palettes can be listed. Keep fewer JSON files in the themes folder to see the rest.",
        ),
        Status::Problem(Problem::OmarchyUnreadable) => gettext(
            locale,
            "The Omarchy palette could not be loaded. Keeping the last usable appearance. See the log for details.",
        ),
        Status::Problem(_) => gettext(
            locale,
            "Custom themes could not be loaded. Run spotifast reload-themes to try again.",
        ),
    }
}

/// Containers: panels, cards, menus, dialogs.
pub const RADIUS: u8 = 8;
pub const RADIUS_SMALL: u8 = 4;
/// Every button, field and menu row: the container's radius less 2.
pub const RADIUS_CONTROL: u8 = 6;
/// Every structural line: borders, dividers, rings.
pub const HAIRLINE: f32 = 0.5;

/// A menu's drop under its ring: tight, never a soft blur.
pub const MENU_SHADOW: Shadow = Shadow {
    offset: [0, 4],
    blur: 8,
    spread: 0,
    color: Color32::TRANSPARENT,
};
/// A dialog's drop, one step deeper than a menu's.
pub const MODAL_SHADOW: Shadow = Shadow {
    offset: [0, 6],
    blur: 10,
    spread: 0,
    color: Color32::TRANSPARENT,
};
/// The crisp 1px drop under every button, pill and card.
pub const DROP: Shadow = Shadow {
    offset: [0, 1],
    blur: 2,
    spread: 0,
    color: Color32::TRANSPARENT,
};

pub trait WithColor {
    fn with_color(self, color: Color32) -> Self;
}

impl WithColor for Shadow {
    fn with_color(mut self, color: Color32) -> Self {
        self.color = color;
        self
    }
}

/// The drop's colour: black at half in dark, the ink at 12% in light.
pub fn drop_color(palette: &Palette) -> Color32 {
    if palette.dark {
        Color32::from_black_alpha(128)
    } else {
        Color32::from_black_alpha(31)
    }
}

/// An overlay's edge: a solid step above it in dark, a faint ring in light.
pub fn overlay_edge(palette: &Palette) -> Color32 {
    if palette.dark {
        palette.surface_active
    } else {
        Color32::from_black_alpha(20)
    }
}

/// The edge of a control on `ground`: three steps above its fill in dark, a
/// faint ring in light, so it reads pressable on whatever it sits on.
pub fn control_edge(palette: &Palette) -> Color32 {
    if palette.dark {
        Color32::from_rgb(0x3a, 0x3a, 0x3a)
    } else {
        Color32::from_black_alpha(20)
    }
}

/// A raised control: its crisp drop, then its fill and edge.
pub fn paint_raised(
    painter: &egui::Painter,
    palette: &Palette,
    rect: egui::Rect,
    radius: f32,
    fill: Color32,
    edge: Color32,
) {
    let corner = CornerRadius::same(radius.round() as u8);
    painter.add(DROP.with_color(drop_color(palette)).as_shape(rect, corner));
    painter.rect(
        rect,
        corner,
        fill,
        Stroke::new(if palette.dark { HAIRLINE } else { 1.0 }, edge),
        egui::StrokeKind::Inside,
    );
}

/// How far a pressed control squeezes: more for small targets.
pub fn press_scale(response: &Response, small: bool) -> f32 {
    if response.is_pointer_button_down_on() {
        if small { 0.92 } else { 0.97 }
    } else {
        1.0
    }
}
pub const ROW_HEIGHT: f32 = 56.0;
pub const COMPACT_ROW_HEIGHT: f32 = 48.0;
/// The compact track list: one line, no cover.
pub const THIN_ROW_HEIGHT: f32 = 36.0;
pub const PLAYER_BAR_HEIGHT: f32 = 88.0;
/// The narrowest either right-hand panel goes. The queue and the lyrics
/// take the same edge and swap places there, so a width that suits one
/// has to suit the other, or the window would jump on the swap.
pub const SIDE_PANEL_MIN_WIDTH: f32 = 280.0;
pub const TOP_BAR_HEIGHT: f32 = 56.0;
pub const CUSTOM_TOP_BAR_HEIGHT: f32 = 48.0;

/// Keep the custom Windows header close to its 36-point caption controls.
/// Linux's custom title bar keeps the ordinary height.
pub fn top_bar_height() -> f32 {
    if cfg!(windows) && fastframe_titlebar::enabled() {
        CUSTOM_TOP_BAR_HEIGHT
    } else {
        TOP_BAR_HEIGHT
    }
}

/// macOS hides the titlebar and draws the window content all the way to the
/// top edge, so whatever sits at the top of the window has to leave room for
/// the traffic lights. Zero everywhere else, and in fullscreen, where the
/// buttons are gone.
pub fn titlebar_inset(ctx: &egui::Context) -> f32 {
    if cfg!(target_os = "macos") && !ctx.input(|input| input.viewport().fullscreen.unwrap_or(false))
    {
        28.0
    } else {
        0.0
    }
}

/// From this size up, titles draw in Inter's display cut, whose tighter
/// spacing is drawn for large text; the text cut reads loose there.
const DISPLAY_FROM: f32 = 20.0;
/// The family of Inter's display cut at regular weight.
const DISPLAY: &str = "inter-display";
/// The family of Inter's display cut at medium, the heaviest weight drawn.
const DISPLAY_MEDIUM: &str = "inter-display-medium";

fn display(size: f32, family: &'static str) -> Option<egui::FontId> {
    (size >= DISPLAY_FROM).then(|| egui::FontId::new(size, egui::FontFamily::Name(family.into())))
}

pub fn regular(size: f32) -> egui::FontId {
    display(size, DISPLAY).unwrap_or_else(|| fastframe_fonts::Weight::Regular.font_id(size))
}

/// Medium (500) is the heaviest weight the interface draws: semibold and
/// bold draw at it too, and hierarchy comes from size and ink instead.
pub fn medium(size: f32) -> egui::FontId {
    display(size, DISPLAY_MEDIUM).unwrap_or_else(|| fastframe_fonts::Weight::Medium.font_id(size))
}

pub fn semibold(size: f32) -> egui::FontId {
    medium(size)
}

pub fn bold(size: f32) -> egui::FontId {
    medium(size)
}

/// How the desktop renders text, read once per process.
///
/// Tests use the platform's default instead of asking the desktop, so they
/// neither wait on D-Bus nor depend on the machine's settings.
pub fn text_rendering() -> fastframe_text::TextRendering {
    static RENDERING: std::sync::OnceLock<fastframe_text::TextRendering> =
        std::sync::OnceLock::new();
    *RENDERING.get_or_init(|| {
        if cfg!(test) {
            fastframe_text::TextRendering::platform_default()
        } else {
            fastframe_text::detect()
        }
    })
}

/// Install fonts, icons, and the base style once.
pub fn install(ctx: &egui::Context) {
    install_fonts(ctx);
    egui_extras::install_image_loaders(ctx);
    fastframe_icons::install::<Icon>(ctx);
    fastframe_titlebar::install(ctx);
    // Colour emoji over every text egui draws (see `crate::emoji`).
    ctx.add_plugin(fastframe_emoji::EmojiPlugin::default());
}

/// Applies the palette to egui's own widgets so dialogs, menus, and text
/// fields agree with the custom views.
pub fn apply(ctx: &egui::Context, palette: &Palette) {
    let mut style = (*ctx.global_style()).clone();
    apply_to_style(&mut style, palette);
    ctx.set_global_style(style);
}

/// Applies a palette to this view and children without changing global style.
pub fn apply_local(ui: &mut egui::Ui, palette: &Palette) {
    apply_to_style(ui.style_mut(), palette);
}

fn apply_to_style(style: &mut egui::Style, palette: &Palette) {
    let visuals = &mut style.visuals;
    *visuals = if palette.dark {
        egui::Visuals::dark()
    } else {
        egui::Visuals::light()
    };
    visuals.dark_mode = palette.dark;
    // Glyph coverage, hinting and sub-pixel positions as the desktop draws
    // them: linear coverage in both themes on Linux, where egui's dark curve
    // (2c - c²) made text heavier than GTK's.
    text_rendering().apply_to_visuals(visuals);
    visuals.panel_fill = palette.panel;
    visuals.window_fill = palette.overlay;
    visuals.extreme_bg_color = palette.surface;
    visuals.faint_bg_color = palette.surface;
    visuals.code_bg_color = palette.surface;
    visuals.override_text_color = Some(palette.text);
    visuals.weak_text_color = Some(palette.secondary);
    visuals.hyperlink_color = palette.text;
    visuals.selection.bg_fill = palette.accent.gamma_multiply(0.35);
    visuals.selection.stroke = Stroke::new(1.0, palette.accent);
    visuals.window_stroke = Stroke::new(HAIRLINE, overlay_edge(palette));
    visuals.window_corner_radius = CornerRadius::same(RADIUS);
    visuals.menu_corner_radius = CornerRadius::same(RADIUS);
    visuals.window_shadow = MODAL_SHADOW.with_color(palette.shadow);
    visuals.popup_shadow = MENU_SHADOW.with_color(palette.shadow);
    let corner = CornerRadius::same(RADIUS_CONTROL);
    for widget in [
        &mut visuals.widgets.inactive,
        &mut visuals.widgets.hovered,
        &mut visuals.widgets.active,
        &mut visuals.widgets.open,
    ] {
        widget.corner_radius = corner;
        widget.bg_stroke = Stroke::NONE;
        widget.fg_stroke = Stroke::new(1.0, palette.text);
        widget.expansion = 0.0;
    }
    visuals.widgets.noninteractive.corner_radius = corner;
    visuals.widgets.noninteractive.bg_fill = palette.panel;
    visuals.widgets.noninteractive.bg_stroke = Stroke::new(HAIRLINE, palette.outline);
    visuals.widgets.noninteractive.fg_stroke = Stroke::new(1.0, palette.text);
    visuals.widgets.inactive.bg_fill = palette.surface;
    visuals.widgets.inactive.weak_bg_fill = palette.surface;
    visuals.widgets.hovered.bg_fill = palette.surface_hover;
    visuals.widgets.hovered.weak_bg_fill = palette.surface_hover;
    visuals.widgets.active.bg_fill = palette.surface_active;
    visuals.widgets.active.weak_bg_fill = palette.surface_active;
    visuals.widgets.open.bg_fill = palette.surface_hover;
    visuals.widgets.open.weak_bg_fill = palette.surface_hover;
    visuals.text_cursor.stroke = Stroke::new(2.0, palette.accent);
    visuals.striped = false;
    visuals.slider_trailing_fill = true;
    visuals.handle_shape = egui::style::HandleShape::Circle;

    use egui::FontFamily::{Monospace, Proportional};
    use egui::{FontId, TextStyle};
    style.text_styles = [
        (TextStyle::Small, FontId::new(12.0, Proportional)),
        (TextStyle::Body, FontId::new(13.0, Proportional)),
        (TextStyle::Button, FontId::new(13.0, Proportional)),
        (TextStyle::Heading, FontId::new(20.0, Proportional)),
        (TextStyle::Monospace, FontId::new(13.0, Monospace)),
    ]
    .into();
    style.spacing.item_spacing = Vec2::new(8.0, 6.0);
    style.spacing.button_padding = Vec2::new(12.0, 6.0);
    style.spacing.interact_size = Vec2::new(40.0, 28.0);
    style.spacing.menu_margin = egui::Margin::same(6);
    style.spacing.window_margin = egui::Margin::same(16);
    style.spacing.scroll = egui::style::ScrollStyle {
        bar_width: 8.0,
        floating_width: 6.0,
        floating_allocated_width: 0.0,
        handle_min_length: 28.0,
        bar_inner_margin: 3.0,
        bar_outer_margin: 2.0,
        dormant_background_opacity: 0.0,
        dormant_handle_opacity: 0.0,
        active_background_opacity: 0.0,
        active_handle_opacity: 0.55,
        interact_handle_opacity: 0.85,
        foreground_color: true,
        ..egui::style::ScrollStyle::floating()
    };
    style.interaction.selectable_labels = false;
    style.interaction.tooltip_delay = 0.4;
    style.animation_time = crate::motion::ANIMATION_TIME;
    style.url_in_tooltip = false;
}

/// Inter at its four weights with the monochrome emoji face right behind it
/// (so every emoji wears the same style, ahead of egui's own pair), then the
/// installed faces for the scripts Inter lacks, drawn the way the desktop
/// renders text. Heavier weights draw at medium: nothing goes past 500.
fn install_fonts(ctx: &egui::Context) {
    let emoji = egui::FontData::from_static(include_bytes!("../assets/fonts/NotoEmoji.ttf"));
    let mut fonts = fastframe_fonts::FontSetup::default()
        .companion("noto_emoji", std::sync::Arc::new(emoji))
        .definitions();
    if let Some(medium) = fonts.font_data.get("inter-medium").cloned() {
        fonts
            .font_data
            .insert("inter-semibold".to_owned(), medium.clone());
        fonts.font_data.insert("inter-bold".to_owned(), medium);
    }
    // Inter's display cut (`opsz` 32) for titles, behind which each family
    // falls back like the medium one does.
    let behind: Vec<String> = fonts
        .families
        .get(&egui::FontFamily::Name("inter-medium".into()))
        .map(|family| family.iter().skip(1).cloned().collect())
        .unwrap_or_default();
    for (name, weight) in [(DISPLAY, 400.0), (DISPLAY_MEDIUM, 500.0)] {
        let mut data = egui::FontData::from_static(fastframe_fonts::INTER);
        data.tweak.coords =
            egui::epaint::text::VariationCoords::new([(b"wght", weight), (b"opsz", 32.0)]);
        fonts.font_data.insert(name.to_owned(), std::sync::Arc::new(data));
        let mut family = vec![name.to_owned()];
        family.extend(behind.iter().cloned());
        fonts
            .families
            .insert(egui::FontFamily::Name(name.into()), family);
    }
    text_rendering().apply_to(&mut fonts);
    ctx.set_fonts(fonts);
}

fastframe_icons::icons! {
    /// Every icon the interface draws. The shared Lucide icons come from
    /// fastframe-icons; the rest are Spotifast's own files.
    pub enum Icon {
        prefix: "spotifast-icon-",
        directory: "../assets/icons/",
        ArrowLeft => lucide "arrow-left",
        ArrowRight => "arrow-right",
        AudioLines => "audio-lines",
        BadgeCheck => "badge-check",
        Bookmark => "bookmark",
        BookmarkFilled => "bookmark-filled",
        Car => "car",
        Cast => "cast",
        Check => lucide "check",
        ChevronDown => lucide "chevron-down",
        ChevronLeft => lucide "chevron-left",
        ChevronRight => lucide "chevron-right",
        ChevronUp => lucide "chevron-up",
        CircleAlert => lucide "circle-alert",
        CircleCheck => lucide "circle-check",
        CirclePlay => "circle-play",
        CirclePlus => "circle-plus",
        CircleX => lucide "circle-x",
        Clock => lucide "clock",
        Compass => "compass",
        Copy => lucide "copy",
        Disc => "disc-3",
        Ellipsis => lucide "ellipsis",
        Expand => "expand",
        Eye => "eye",
        EyeOff => "eye-off",
        ExternalLink => lucide "external-link",
        Gamepad => "gamepad-2",
        Globe => "globe",
        GripVertical => "grip-vertical",
        Headphones => "headphones",
        Heart => "heart",
        HeartFilled => "heart-filled",
        House => "house",
        Info => lucide "info",
        Laptop => "laptop",
        Library => "library",
        LayoutGrid => "layout-grid",
        LayoutList => "layout-list",
        ListEnd => "list-end",
        ListMusic => "list-music",
        ListPlus => "list-plus",
        ListVideo => "list-video",
        Loader => "loader-circle",
        Lock => lucide "lock",
        LogOut => lucide "log-out",
        Mic => lucide "mic",
        Minus => lucide "minus",
        Monitor => lucide "monitor",
        Moon => lucide "moon",
        Music => "music",
        Pause => lucide "pause",
        PauseFilled => "pause-filled",
        PanelLeft => lucide "panel-left",
        Pin => lucide "pin",
        PinOff => lucide "pin-off",
        Pencil => lucide "pencil",
        Play => lucide "play",
        PlayFilled => "play-filled",
        Plus => lucide "plus",
        Radio => "radio",
        Refresh => lucide "refresh-cw",
        Repeat => "repeat",
        Repeat1 => "repeat-1",
        Search => lucide "search",
        Settings => lucide "settings",
        Shrink => "shrink",
        Shuffle => "shuffle",
        SkipBack => "skip-back",
        SkipBackFilled => "skip-back-filled",
        SkipForward => "skip-forward",
        SkipForwardFilled => "skip-forward-filled",
        Smartphone => lucide "smartphone",
        Sparkles => "sparkles",
        Speaker => "speaker",
        Square => "square",
        SquarePen => lucide "square-pen",
        Sun => lucide "sun",
        Tablet => "tablet",
        Trash => lucide "trash-2",
        TrendingUp => "trending-up",
        Tv => "tv",
        User => lucide "user",
        Users => lucide "users",
        Volume => "volume",
        Volume1 => "volume-1",
        Volume2 => lucide "volume-2",
        VolumeX => lucide "volume-x",
        Watch => "watch",
        WifiOff => "wifi-off",
        X => lucide "x",
        Zap => "zap",
    }
}

/// A static icon.
pub fn icon(ui: &mut egui::Ui, icon: Icon, size: f32, color: Color32) -> Response {
    ui.add(icon.image(color, size))
}

/// Paints an icon centred in `rect` without allocating space.
pub fn paint_icon(ui: &egui::Ui, icon: Icon, rect: egui::Rect, size: f32, color: Color32) {
    let icon_rect = egui::Rect::from_center_size(
        rect.center() + play_glyph_offset(icon, size),
        Vec2::splat(size),
    );
    icon.image(color, size).paint_at(ui, icon_rect);
}

/// Make keyboard focus visible without changing the control's layout.
pub fn focus_ring(ui: &egui::Ui, response: &Response) {
    if response.has_focus() {
        ui.painter().rect_stroke(
            response.rect.expand(2.0),
            4.0,
            ui.visuals().selection.stroke,
            egui::StrokeKind::Outside,
        );
    }
    if response.gained_focus() {
        response.scroll_to_me(None);
    }
}

/// The padding [`icon_button`] keeps around its glyph on every side. A
/// caller that places an icon button inside a fixed box must give the box
/// at least `size + ICON_BUTTON_PAD`: in a tighter one, egui clamps the
/// centered layout to the box's top edge and the glyph lands off-center.
pub const ICON_BUTTON_PAD: f32 = 12.0;

/// A frameless icon control whose colour lifts on hover.
pub fn icon_button(
    ui: &mut egui::Ui,
    icon: Icon,
    size: f32,
    color: Color32,
    hover: Color32,
    tooltip: &str,
) -> Response {
    let edge = size + ICON_BUTTON_PAD;
    let (rect, response) = ui.allocate_exact_size(Vec2::splat(edge), Sense::click());
    response.widget_info(|| {
        egui::WidgetInfo::labeled(egui::WidgetType::Button, ui.is_enabled(), tooltip)
    });
    if ui.is_rect_visible(rect) {
        let tint = if response.hovered() || response.has_focus() {
            hover
        } else {
            color
        };
        let scale = if response.is_pointer_button_down_on() {
            0.92
        } else {
            1.0
        };
        paint_icon(ui, icon, rect, size * scale, tint);
    }
    focus_ring(ui, &response);
    if tooltip.is_empty() {
        response
    } else {
        response.on_hover_text(tooltip)
    }
}

/// Horizontal offset that optically centers play triangles.
///
/// Lucide includes a 1/24-width shift; a measured 3% shift centers the icon at
/// Spotifast's sizes. Use this everywhere instead of per-call adjustments.
pub fn play_glyph_offset(icon: Icon, icon_size: f32) -> Vec2 {
    if matches!(icon, Icon::PlayFilled | Icon::Play) {
        Vec2::new(icon_size * (0.03 - 1.0 / 24.0), 0.0)
    } else {
        Vec2::ZERO
    }
}

/// The app's mark: a disc in the ink colour with a play triangle cut from
/// it in the page colour, so it follows the monochrome palette.
pub fn logo(ui: &egui::Ui, center: egui::Pos2, diameter: f32) {
    let visuals = ui.visuals();
    let disc = visuals.override_text_color.unwrap_or(visuals.text_color());
    let cut = visuals.panel_fill;
    let painter = ui.painter();
    painter.circle_filled(center, diameter / 2.0, disc);
    let side = diameter * 0.36;
    let offset = Vec2::new(side * 0.12, 0.0);
    let c = center + offset;
    let h = side * 0.866;
    painter.add(egui::Shape::convex_polygon(
        vec![
            c + Vec2::new(-h / 2.0, -side / 2.0),
            c + Vec2::new(h / 2.0, 0.0),
            c + Vec2::new(-h / 2.0, side / 2.0),
        ],
        cut,
        Stroke::NONE,
    ));
}

pub fn circle_button(
    ui: &mut egui::Ui,
    icon: Icon,
    diameter: f32,
    fill: Color32,
    fill_hover: Color32,
    icon_color: Color32,
    tooltip: &str,
) -> Response {
    let (rect, response) = ui.allocate_exact_size(Vec2::splat(diameter), Sense::click());
    response.widget_info(|| {
        egui::WidgetInfo::labeled(egui::WidgetType::Button, ui.is_enabled(), tooltip)
    });
    if ui.is_rect_visible(rect) {
        let hovered = response.hovered();
        let scale = press_scale(&response, diameter < 28.0);
        let radius = diameter / 2.0 * scale;
        let fill = if hovered { fill_hover } else { fill };
        if fill.a() == 255 {
            let disc = egui::Rect::from_center_size(rect.center(), Vec2::splat(radius * 2.0));
            ui.painter().add(
                DROP.with_color(Color32::from_black_alpha(90))
                    .as_shape(disc, CornerRadius::same(radius.round() as u8)),
            );
        }
        ui.painter().circle_filled(rect.center(), radius, fill);
        let icon_size = diameter * 0.46 * scale;
        let offset = play_glyph_offset(icon, icon_size);
        let icon_rect =
            egui::Rect::from_center_size(rect.center() + offset, Vec2::splat(icon_size));
        icon.image(icon_color, icon_size).paint_at(ui, icon_rect);
    }
    focus_ring(ui, &response);
    if tooltip.is_empty() {
        response
    } else {
        response.on_hover_text(tooltip)
    }
}

/// A disc the size of a [`circle_button`] whose icon is replaced by a
/// spinner: the pressed play button itself shows that Spotify is reacting.
pub fn circle_spinner(
    ui: &mut egui::Ui,
    diameter: f32,
    fill: Color32,
    spin: Color32,
    tooltip: &str,
) -> Response {
    let (rect, response) = ui.allocate_exact_size(Vec2::splat(diameter), Sense::hover());
    response.widget_info(|| {
        egui::WidgetInfo::labeled(
            egui::WidgetType::ProgressIndicator,
            ui.is_enabled(),
            tooltip,
        )
    });
    if ui.is_rect_visible(rect) {
        ui.painter()
            .circle_filled(rect.center(), diameter / 2.0, fill);
        let mut child = ui.new_child(egui::UiBuilder::new().max_rect(rect).layout(
            egui::Layout::centered_and_justified(egui::Direction::LeftToRight),
        ));
        spinner(&mut child, diameter * 0.55, spin);
    }
    if tooltip.is_empty() {
        response
    } else {
        response.on_hover_text(tooltip)
    }
}

/// A pill-shaped text button: filled for the primary action, outlined otherwise.
pub fn pill_button(ui: &mut egui::Ui, palette: &Palette, label: &str, primary: bool) -> Response {
    let font = medium(13.0);
    let color = if primary {
        palette.on_accent
    } else {
        palette.text
    };
    let galley = ui.painter().layout_no_wrap(label.to_string(), font, color);
    let padding = Vec2::new(14.0, 0.0);
    let size = Vec2::new(galley.size().x + padding.x * 2.0, 32.0);
    let (rect, response) = ui.allocate_exact_size(size, Sense::click());
    response.widget_info(|| {
        egui::WidgetInfo::labeled(egui::WidgetType::Button, ui.is_enabled(), label)
    });
    if ui.is_rect_visible(rect) {
        let hovered = response.hovered();
        let scale = press_scale(&response, false);
        let shown = egui::Rect::from_center_size(rect.center(), rect.size() * scale);
        let radius = f32::from(RADIUS_CONTROL);
        let (fill, edge) = if primary {
            let fill = if hovered {
                palette.accent_hover
            } else {
                palette.accent
            };
            (fill, if palette.dark { fill } else { palette.window })
        } else {
            let fill = if hovered {
                palette.surface_hover
            } else {
                palette.surface
            };
            (fill, control_edge(palette))
        };
        paint_raised(ui.painter(), palette, shown, radius, fill, edge);
        let pos = rect.center() - galley.size() / 2.0;
        ui.painter().galley(pos, galley, color);
    }
    focus_ring(ui, &response);
    response
}

/// A muted button with an icon and label, for row and header actions.
pub fn soft_button(
    ui: &mut egui::Ui,
    palette: &Palette,
    icon: Option<Icon>,
    label: &str,
    active: bool,
) -> Response {
    soft_button_inner(ui, palette, icon, label, active, false).0
}

/// A [`soft_button`] whose icon turns into a cross on hover, allowing the
/// entry to be dismissed. The returned flag reports clicks on that cross.
pub fn soft_button_dismiss(
    ui: &mut egui::Ui,
    palette: &Palette,
    icon: Icon,
    label: &str,
) -> (Response, bool) {
    soft_button_inner(ui, palette, Some(icon), label, false, true)
}

/// The width `soft_button` gives a button without an icon, for laying out
/// a row of them before drawing it.
pub fn soft_button_width(ui: &egui::Ui, label: &str) -> f32 {
    let galley = crate::bidi::layout_line(ui.painter(), label, medium(13.0), Color32::WHITE);
    galley.size().x + 24.0
}

fn soft_button_inner(
    ui: &mut egui::Ui,
    palette: &Palette,
    icon: Option<Icon>,
    label: &str,
    active: bool,
    dismissible: bool,
) -> (Response, bool) {
    let font = medium(13.0);
    let color = if active { palette.window } else { palette.text };
    let galley = crate::bidi::layout_line(ui.painter(), label, font, color);
    let icon_size = 15.0;
    let icon_width = if icon.is_some() { icon_size + 6.0 } else { 0.0 };
    let padding = Vec2::new(12.0, 7.0);
    let size = Vec2::new(galley.size().x + icon_width, galley.size().y) + padding * 2.0;
    let (rect, response) = ui.allocate_exact_size(size, Sense::click());
    response.widget_info(|| {
        egui::WidgetInfo::labeled(egui::WidgetType::Button, ui.is_enabled(), label)
    });
    let icon_rect = egui::Rect::from_center_size(
        egui::pos2(rect.left() + padding.x + icon_size / 2.0, rect.center().y),
        Vec2::splat(icon_size),
    );
    // Claimed after the button, so the cross sits on top and keeps its own click.
    let dismiss = (dismissible && icon.is_some()).then(|| {
        let dismiss = ui.interact(
            icon_rect.expand(3.0),
            response.id.with("dismiss"),
            Sense::click(),
        );
        dismiss.widget_info(|| {
            egui::WidgetInfo::labeled(
                egui::WidgetType::Button,
                ui.is_enabled(),
                format!("Remove {label}"),
            )
        });
        dismiss
    });
    let dismissed = dismiss.as_ref().is_some_and(Response::clicked);
    let over_dismiss = dismiss
        .as_ref()
        .is_some_and(|dismiss| dismiss.hovered() || dismiss.has_focus());
    if ui.is_rect_visible(rect) {
        let hovered = response.hovered() || over_dismiss;
        let fill = if active {
            palette.text
        } else if hovered {
            palette.surface_hover
        } else {
            palette.surface
        };
        let edge = if active { fill } else { control_edge(palette) };
        let shown = egui::Rect::from_center_size(
            rect.center(),
            rect.size() * press_scale(&response, false),
        );
        paint_raised(ui.painter(), palette, shown, shown.height() / 2.0, fill, edge);
        let mut x = rect.left() + padding.x;
        if let Some(icon) = icon {
            let icon = if dismiss.is_some() && hovered {
                Icon::X
            } else {
                icon
            };
            icon.image(color, icon_size).paint_at(ui, icon_rect);
            x += icon_width;
        }
        let pos = egui::pos2(x, rect.center().y - galley.size().y / 2.0);
        ui.painter().galley(pos, galley, color);
    }
    focus_ring(ui, &response);
    if let Some(dismiss) = dismiss {
        focus_ring(ui, &dismiss);
    }
    (response, dismissed)
}

/// Asks for the next frame `interval` from now.
///
/// egui takes one predicted frame off every delayed repaint, and egui-winit
/// leaves that prediction at 1/60 s whatever the display, so asking egui for
/// 33 ms brought the frame back after 16 ms. The prediction is added back
/// here, for animations that mean to run slower than the display.
pub fn repaint_after(ctx: &egui::Context, interval: std::time::Duration) {
    let predicted = ctx.input(|input| input.predicted_dt);
    ctx.request_repaint_after(interval + std::time::Duration::from_secs_f32(predicted));
}

/// Asks for a moving visualiser's next frame at `rate` frames a second, from
/// [`crate::power::visualiser_fps`]: 0 is the display's own rate, and `None`
/// asks for nothing, since nobody can see it.
pub fn visualiser_frame(ctx: &egui::Context, rate: Option<u32>) {
    let Some(rate) = rate else {
        return;
    };
    if rate == 0 {
        // The display paces it, through the vsync swap or, on Wayland, the
        // compositor's frame callback that eframe waits for.
        ctx.request_repaint();
        return;
    }
    let interval = 1.0 / f64::from(rate);
    let id = egui::Id::new("visualiser-frame-due");
    let now = ctx.input(|input| input.time);
    let pass = ctx.cumulative_pass_nr();
    let (mut due, seen) = ctx
        .data(|data| data.get_temp::<(f64, u64)>(id))
        .unwrap_or((now, u64::MAX));
    // Count each pass once, however many visualisers it draws.
    if seen != pass {
        due = next_beat(due, now, interval);
    }
    ctx.data_mut(|data| data.insert_temp(id, (due, pass)));
    let wait = due - now;
    if wait <= 0.0 {
        ctx.request_repaint();
    } else {
        repaint_after(ctx, std::time::Duration::from_secs_f64(wait));
    }
}

/// When the frame after one drawn at `now` is due, when this one was `due`.
///
/// Frames are due on a fixed beat, each one interval after the last was due
/// rather than after it was drawn, so a rate the display does not divide
/// evenly (60 on a 144 Hz screen) still averages out to the rate asked for,
/// and a rate equal to the display's does not slip to every other refresh.
/// A frame up to a millisecond early counts as on time; one drawn before
/// that (something else asked for it) keeps the beat; and after a pause
/// the beat starts again from now rather than rushing to catch up.
fn next_beat(due: f64, now: f64, interval: f64) -> f64 {
    if now + 0.001 < due {
        due
    } else if now - due > interval {
        now + interval
    } else {
        due + interval
    }
}

/// An animated busy indicator paced independently of the graphics driver.
pub fn spinner(ui: &mut egui::Ui, size: f32, color: Color32) -> Response {
    let (rect, response) = ui.allocate_exact_size(Vec2::splat(size), Sense::hover());
    if ui.is_rect_visible(rect) {
        ui.ctx()
            .request_repaint_after(std::time::Duration::from_millis(33));
        let radius = size / 2.0 - 2.0;
        let start = ui.input(|input| input.time) * std::f64::consts::TAU * 1.2;
        let sweep = 250_f64.to_radians();
        let points = (0..20)
            .map(|index| {
                let angle = start + sweep * f64::from(index) / 19.0;
                let (sin, cos) = angle.sin_cos();
                rect.center() + radius * egui::vec2(cos as f32, sin as f32)
            })
            .collect();
        ui.painter()
            .add(egui::Shape::line(points, Stroke::new(2.0, color)));
    }
    response
}

/// Truncated single-line text in a given font and colour.
pub fn text(
    ui: &mut egui::Ui,
    text: impl Into<String>,
    font: egui::FontId,
    color: Color32,
) -> Response {
    let text = text.into();
    if crate::bidi::is_rtl(&text) {
        // Laid out here so a cut lands at the reading end, on the left.
        let galley = crate::bidi::layout(
            ui.painter(),
            &text,
            font,
            color,
            ui.available_width(),
            1,
            Some(crate::bidi::ELLIPSIS),
        );
        return ui.add(egui::Label::new(galley).selectable(false));
    }
    ui.add(
        egui::Label::new(egui::RichText::new(text).font(font).color(color))
            .truncate()
            .selectable(false),
    )
}

/// Single-line text that acts like a link: underlines on hover, clickable.
pub fn link(
    ui: &mut egui::Ui,
    text: impl Into<String>,
    font: egui::FontId,
    color: Color32,
) -> Response {
    let text = text.into();
    let response = if crate::bidi::is_rtl(&text) {
        let galley = crate::bidi::layout(
            ui.painter(),
            &text,
            font,
            color,
            ui.available_width(),
            1,
            Some(crate::bidi::ELLIPSIS),
        );
        ui.add(
            egui::Label::new(galley)
                .selectable(false)
                .sense(Sense::click()),
        )
    } else {
        ui.add(
            egui::Label::new(egui::RichText::new(text.clone()).font(font).color(color))
                .truncate()
                .selectable(false)
                .sense(Sense::click()),
        )
    };
    response
        .widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Link, ui.is_enabled(), &text));
    focus_ring(ui, &response);
    if response.hovered() {
        let rect = response.rect;
        ui.painter()
            .hline(rect.x_range(), rect.bottom() - 1.0, Stroke::new(1.0, color));
    }
    response.on_hover_cursor(egui::CursorIcon::PointingHand)
}

pub fn section_title(ui: &mut egui::Ui, palette: &Palette, label: &str) -> Response {
    text(ui, label, bold(17.0), palette.text)
}

pub fn subtle(ui: &mut egui::Ui, palette: &Palette, label: &str) -> Response {
    text(ui, label, regular(13.0), palette.secondary)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The logo is drawn, not uploaded: a disc in the ink colour with a
    /// play triangle cut from it, so it follows the monochrome palette.
    #[test]
    fn the_logo_is_drawn_in_the_palette() {
        let ctx = egui::Context::default();
        let mut output = ctx.run_ui(egui::RawInput::default(), |ui| {
            logo(ui, egui::pos2(40.0, 40.0), 40.0);
        });
        assert!(
            output
                .textures_delta
                .set
                .iter()
                .all(|(id, _)| *id == egui::TextureId::default()),
            "only egui's own font atlas"
        );
        assert!(output.shapes.len() >= 2, "a disc and a triangle");
        output.textures_delta.clear();
    }

    /// Palette files name the sixteen colours every app shares and
    /// Spotifast's own `tint`, and only those: a typo is an invalid file,
    /// not an ignored colour.
    #[test]
    fn palette_files_set_every_base_colour() {
        use fastframe_theme::Palette as _;
        for name in fastframe_theme::BASE_COLORS.iter().chain(&["tint"]) {
            let mut palette = Palette::dark();
            assert!(palette.set(name, Color32::from_rgb(1, 2, 3)), "{name}");
            assert_ne!(palette, Palette::dark(), "{name}");
        }
        assert!(!Palette::dark().set("typo", Color32::RED));
        assert_eq!(Palette::dark().tint, Color32::TRANSPARENT);
        assert_eq!(Palette::light().tint, Color32::TRANSPARENT);
        let light: Palette =
            fastframe_theme::parse_palette(r##"{"base":"light","colors":{"accent":"#8c3fa5"}}"##)
                .unwrap();
        assert!(!light.dark);
        assert_eq!(light.accent, Color32::from_rgb(140, 63, 165));
        assert_eq!(light.window, Palette::light().window);
    }

    /// Ristretto's brown window must not open blue-grey menus.
    #[test]
    fn menus_follow_a_palette_that_leaves_overlay_out() {
        let shared: Palette = fastframe_theme::presets::themes()
            .find(|theme: &CustomTheme| theme.filename == "Ristretto.json")
            .unwrap()
            .palette;
        let [r, _, b, _] = shared.overlay.to_array();
        assert!(r > b, "{:?}", shared.overlay);
        assert_ne!(shared.overlay, Palette::dark().overlay);

        let latte: Palette = fastframe_theme::parse_palette(
            r##"{"base":"light","colors":{"window":"#eff1f5","panel":"#edeff3"}}"##,
        )
        .unwrap();
        assert_eq!(latte.overlay, latte.panel);

        let own: Palette = fastframe_theme::parse_palette(
            r##"{"colors":{"window":"#2c2525","overlay":"#010203"}}"##,
        )
        .unwrap();
        assert_eq!(own.overlay, Color32::from_rgb(1, 2, 3));
        let accent_only: Palette =
            fastframe_theme::parse_palette(r##"{"colors":{"accent":"#8c3fa5"}}"##).unwrap();
        assert_eq!(accent_only.overlay, Palette::dark().overlay);
    }

    /// Compared line by line: a Windows checkout may turn the files' line
    /// endings into CRLF, which no Linux package ships.
    #[test]
    fn the_shipped_omarchy_files_are_the_shared_ones() {
        let lines = |text: &str| text.replace("\r\n", "\n");
        assert_eq!(
            lines(include_str!("../contrib/omarchy/spotifast-theme")),
            lines(&fastframe_theme::omarchy::hook_script("spotifast"))
        );
        // The first template was the shared one, so an unchanged copy of it
        // is recognised and upgraded.
        assert_eq!(
            lines(include_str!("omarchy_template_v1.json.tpl")),
            lines(fastframe_theme::omarchy::BASE_TEMPLATE)
        );
    }

    /// Spotifast's own template takes Omarchy's semantic shades: the panels
    /// its darker background, selections its selection, outlines its muted
    /// colour, menus its lighter background.
    #[test]
    fn the_omarchy_template_uses_the_themes_own_shades() {
        let colors = "accent\t#7fbbb3\nbackground\t#2d353b\ndark_background\t#21272c\n\
            darker_background\t#181d20\nlighter_background\t#343f44\nforeground\t#d3c6aa\n\
            muted\t#475258\nselection\t#3d484d\nred\t#e67e80\nyellow\t#dbbc7f\nmode\tdark\n";
        let text = fastframe_theme::omarchy::render_seed::<Palette>(
            include_str!("../contrib/omarchy/spotifast.json.tpl"),
            colors,
        )
        .unwrap();
        let palette: Palette = fastframe_theme::parse_palette(&text).unwrap();
        assert!(palette.dark);
        assert_eq!(palette.window, Color32::from_rgb(0x2d, 0x35, 0x3b));
        assert_eq!(palette.panel, Color32::from_rgb(0x21, 0x27, 0x2c));
        assert_eq!(palette.surface_active, Color32::from_rgb(0x3d, 0x48, 0x4d));
        assert_eq!(palette.outline, Color32::from_rgb(0x3a, 0x44, 0x4a));
        assert_eq!(palette.accent, Color32::from_rgb(0x7f, 0xbb, 0xb3));
        assert!(palette.tint.a() > 0 && palette.tint.a() < 64);
        assert!(palette.shadow.a() < 255);
    }

    #[test]
    fn every_catalog_problem_has_a_sentence() {
        let catalog = Catalog::default();
        assert_eq!(catalog_detail(&catalog, Locale::English, None), "");
        assert!(
            catalog_detail(&catalog, Locale::English, Some("gone.json")).contains("last usable")
        );
    }

    /// A palette replaces egui's visuals, which must not take back the
    /// desktop's text rendering: on Linux, linear coverage in both themes.
    #[test]
    fn palettes_keep_the_desktops_text_rendering() {
        for palette in [Palette::dark(), Palette::light()] {
            let ctx = egui::Context::default();
            apply(&ctx, &palette);
            let options = ctx.global_style().visuals.text_options;
            assert_eq!(
                options.color_transfer_function,
                text_rendering().color_transfer_function(palette.dark),
                "dark: {}",
                palette.dark
            );
            if cfg!(target_os = "linux") {
                assert_eq!(
                    options.color_transfer_function,
                    egui::epaint::FontColorTransferFunction::Off
                );
            }
            assert!(options.subpixel_binning);
        }
    }

    /// Native desktop apps keep the arrow over buttons and switch to the
    /// hand only over links (#508).
    #[test]
    fn only_links_show_the_hand_cursor() {
        let ctx = egui::Context::default();
        install(&ctx);
        let palette = Palette::dark();
        let draw = |ctx: &egui::Context, pointer: Option<egui::Pos2>| {
            let mut rects = (egui::Rect::NOTHING, egui::Rect::NOTHING);
            let input = egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    egui::vec2(400.0, 200.0),
                )),
                events: pointer
                    .map(|at| vec![egui::Event::PointerMoved(at)])
                    .unwrap_or_default(),
                ..Default::default()
            };
            let mut output = ctx.run_ui(input, |ui| {
                rects.0 = pill_button(ui, &palette, "Play", true).rect;
                rects.1 = link(ui, "Bonobo", regular(14.0), palette.text).rect;
            });
            output.textures_delta.clear();
            (rects, output.platform_output.cursor_icon)
        };
        draw(&ctx, None);
        let ((button, link_rect), _) = draw(&ctx, None);
        let (_, over_button) = draw(&ctx, Some(button.center()));
        assert_eq!(over_button, egui::CursorIcon::Default);
        let (_, over_link) = draw(&ctx, Some(link_rect.center()));
        assert_eq!(over_link, egui::CursorIcon::PointingHand);
    }

    #[test]
    fn a_local_palette_keeps_spotifasts_widget_style_local() {
        let ctx = egui::Context::default();
        apply(&ctx, &Palette::light());
        let dark = Palette::dark();
        let mut output = ctx.run_ui(Default::default(), |ui| {
            apply_local(ui, &dark);
            let style = ui.style();
            assert!(style.visuals.dark_mode);
            assert_eq!(
                style.visuals.widgets.inactive.corner_radius,
                CornerRadius::same(RADIUS_SMALL + 2)
            );
            assert_eq!(
                style.visuals.selection.stroke,
                Stroke::new(1.0, dark.accent)
            );
            assert_eq!(style.spacing.button_padding, Vec2::new(12.0, 6.0));
        });
        output.textures_delta.clear();
        assert!(!ctx.global_style().visuals.dark_mode);
    }

    #[test]
    fn fonts_install_and_layout_emojis() {
        let ctx = egui::Context::default();
        install(&ctx);
        let mut output = ctx.run_ui(egui::RawInput::default(), |ui| {
            let galley = ui.painter().layout_no_wrap(
                "Rosewood 🔥 Otomo 🎵 ❤️ 🚀".to_string(),
                regular(14.0),
                Color32::WHITE,
            );
            assert!(galley.rows[0].glyphs.len() >= 5);
        });
        output.textures_delta.clear();
    }

    /// The monochrome emoji face comes right after Inter at every weight
    /// and in the monospace family, ahead of egui's own emoji pair.
    #[test]
    fn the_emoji_face_follows_inter_everywhere() {
        let ctx = egui::Context::default();
        install(&ctx);
        ctx.run_ui(egui::RawInput::default(), |_| {})
            .textures_delta
            .clear();
        let fonts = ctx.fonts(|fonts| fonts.definitions().clone());
        for weight in fastframe_fonts::Weight::ALL {
            let family = &fonts.families[&weight.family()];
            assert_eq!(family[..2], [weight.name(), "noto_emoji"], "{weight:?}");
        }
        assert_eq!(
            fonts.families[&egui::FontFamily::Monospace][1],
            "noto_emoji"
        );
    }

    #[test]
    fn fonts_install_and_layout_mixed_cjk() {
        let ctx = egui::Context::default();
        install(&ctx);
        let mut output = ctx.run_ui(egui::RawInput::default(), |ui| {
            let galley = ui.painter().layout_no_wrap(
                "Track 87: 恋におちて -Fall in love- (Live)".to_string(),
                regular(14.0),
                Color32::WHITE,
            );
            assert!(!galley.rows.is_empty());
            assert!(galley.rows[0].glyphs.len() >= 10);
        });
        output.textures_delta.clear();
    }

    /// An animation asking for its next frame in 33 ms gets it in 33 ms, not
    /// in the 16 ms left after egui's predicted frame.
    #[test]
    fn a_timed_repaint_waits_the_whole_interval() {
        let ctx = egui::Context::default();
        let delays = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
        let seen = std::sync::Arc::clone(&delays);
        ctx.set_request_repaint_callback(move |info| seen.lock().unwrap().push(info.delay));
        repaint_after(&ctx, std::time::Duration::from_millis(33));
        let delays = delays.lock().unwrap();
        assert_eq!(delays.len(), 1);
        let ms = delays[0].as_secs_f64() * 1_000.0;
        assert!((ms - 33.0).abs() < 0.5, "{ms} ms");
    }

    /// A visualiser nobody can see asks for no frames at all.
    #[test]
    fn an_unseen_visualiser_asks_for_no_frame() {
        let ctx = egui::Context::default();
        let asked = std::sync::Arc::new(std::sync::atomic::AtomicU32::new(0));
        let seen = std::sync::Arc::clone(&asked);
        ctx.set_request_repaint_callback(move |_| {
            seen.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        });
        visualiser_frame(&ctx, None);
        assert_eq!(asked.load(std::sync::atomic::Ordering::Relaxed), 0);
        visualiser_frame(&ctx, Some(30));
        assert_eq!(asked.load(std::sync::atomic::Ordering::Relaxed), 1);
    }

    /// Frames drawn in one second of a display refreshing `hz` times, when
    /// the visualiser asks for `rate`: each frame lands on the first refresh
    /// at or after it is due.
    fn frames_in_a_second(hz: u32, rate: u32) -> u32 {
        let refresh = 1.0 / f64::from(hz);
        let interval = 1.0 / f64::from(rate);
        let mut due = 0.0;
        let mut drawn = 0;
        for tick in 0..hz {
            let now = f64::from(tick) * refresh;
            if now + 0.001 >= due {
                drawn += 1;
                due = next_beat(due, now, interval);
            }
        }
        drawn
    }

    /// The beat holds the rate asked for whether or not the display divides
    /// it, and a rate equal to the display's draws every refresh.
    #[test]
    fn the_visualiser_keeps_its_beat_on_any_display() {
        assert_eq!(frames_in_a_second(144, 144), 144, "no slipped refreshes");
        assert_eq!(frames_in_a_second(60, 60), 60);
        assert_eq!(frames_in_a_second(144, 72), 72);
        let sixty = frames_in_a_second(144, 60);
        assert!((59..=61).contains(&sixty), "60 on 144 Hz drew {sixty}");
        let thirty = frames_in_a_second(165, 30);
        assert!((29..=31).contains(&thirty), "30 on 165 Hz drew {thirty}");
        assert_eq!(frames_in_a_second(60, 144), 60, "never above the display");
    }

    /// A frame something else asked for keeps the beat, and a pause starts
    /// it again from now instead of rushing frames to catch up.
    #[test]
    fn the_visualiser_beat_ignores_extra_frames_and_restarts_after_a_pause() {
        let interval = 1.0 / 60.0;
        assert_eq!(next_beat(1.0, 0.99, interval), 1.0, "early frame");
        assert_eq!(next_beat(1.0, 1.0, interval), 1.0 + interval);
        assert_eq!(
            next_beat(1.0, 5.0, interval),
            5.0 + interval,
            "after a pause"
        );
    }
}
