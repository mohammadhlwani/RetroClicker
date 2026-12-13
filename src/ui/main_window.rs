use iced::widget::text::IntoFragment;
use iced::widget::{
    Column, Space, Text, button, checkbox, column, container, image, mouse_area, opaque, radio, row, rule,
    scrollable, stack, text, text_input, tooltip,
};
use iced::{Alignment, Background, Border, Color, Element, Fill, Font, Length, Shadow, Theme, Vector};

use crate::app::{
    AppLanguage, KeyCapture, LimitMode, Message, Page, RetroClick, RunMode, SaveTargetMode, StatusTone, StepKind,
    TUTORIAL_SIZE, ThemeChoice,
};
use crate::i18n::{self, I18n};
use crate::platform::{Hotkey, WindowInfo};

const DHIKR_PHRASES: [(&str, &str); 15] = [
    ("سبحان الله وبحمده، سبحان الله العظيم", "Glory and praise be to God, Glory be to God the Supreme."),
    (
        "أستغفر الله العظيم الذي لا إله إلا هو الحي القيوم وأتوب إليه",
        "I seek forgiveness from God the Almighty, there is no god but Him, the Ever-Living, the Sustainer, and I turn to Him in repentance.",
    ),
    (
        "لا إله إلا أنت سبحانك إني كنت من الظالمين",
        "There is no god but You; glory be to You, indeed I have been among the wrongdoers.",
    ),
    (
        "اللهم صل على نبينا محمد وعلى آله وصحبه وسلم",
        "O God, send peace and blessings upon Prophet Muhammad, his family, and his companions.",
    ),
    (
        "رضيت بالله ربا وبالاسلام دينا ومحمد نبيا ورسولا",
        "I am content with God as my Lord, Islam as my way, and Muhammad as a Messenger.",
    ),
    ("اللهم اغفر لي ولوالدي وللمؤمنين", "O God, forgive me, my parents, and all believers."),
    (
        "لا إله إلا الله وحده لا شريك له له الملك وله الحمد وهو على كل شيء قدير",
        "There is no god but God alone; to Him belongs all dominion and praise, and He is capable of all things.",
    ),
    (
        "إذا قضى الله الأمر في السماء ضربت الملائكة بأجنحتها خضعاناً لقوله",
        "When God decrees a matter in the heavens, the angels beat their wings in humility to His word.",
    ),
    (
        "أيها الرب إله إسرائيل، ليس إله مثلك في السماء من فوق ولا على الأرض من أسفل",
        "O Lord, God of Israel, there is no god like You in heaven above or on earth below.",
    ),
    (
        "اطلبوا الرزق من عند من في السماء، فإنه يرزق الطير في السماء",
        "Seek provision from the One in heaven, for He provides for the birds in the sky.",
    ),
    (
        "يا إله من في السماء، لا تكلني إلى أحد سواك",
        "O God of those in the heavens, do not leave me to rely on anyone other than You.",
    ),
    (
        "من كان يعبد محمداً فإن محمداً قد مات، ومن كان يعبد الله فإن الله في السماء حي لا يموت",
        "Whoever worshipped Muhammad, Muhammad has passed away; whoever worships God, God is in heaven, Ever-Living and never dies.",
    ),
    (
        "أنا الله فوق عبادي، وعرشي فوق جميع خلقي، وأنا على عرشي أدبر أمر عبادي، ولا يخفى عليّ شيء في السماء ولا في الأرض",
        "I am God above My servants, My Throne is above all creation, and nothing in heaven or earth is hidden from Me.",
    ),
    (
        "ارحموا من في الأرض يرحمكم من في السماء",
        "Show mercy to those on earth, and the One in heaven will show mercy to you.",
    ),
    (
        "يا حي يا قيوم برحمتك أستغيث، أصلح لي شأني كله ولا تكلني إلى نفسي طرفة عين",
        "O Ever-Living, O Sustainer, by Your mercy I seek help; set all my affairs right and do not leave me to myself for a blink of an eye.",
    ),
];

const fn rgb(r: f32, g: f32, b: f32) -> Color {
    Color { r, g, b, a: 1.0 }
}

const fn rgba(r: f32, g: f32, b: f32, a: f32) -> Color {
    Color { r, g, b, a }
}

const WHITE: Color = Color::WHITE;
const BLACK: Color = Color::BLACK;

#[derive(Copy, Clone)]
struct ThemePalette {
    app_bg: Color,
    sidebar_bg: Color,
    panel_bg: Color,
    header_bg: Color,
    footer_bg: Color,
    border_color: Color,
    accent: Color,
    accent_text: Color,
    active_nav_bg: Color,
    active_nav_border: Color,
    text_primary: Color,
    text_heading: Color,
    text_muted: Color,
    input_bg: Color,
    radius: f32,
    border_width: f32,
    brand_icon: &'static str,
    heading_font: Font,
    body_font: Font,
    /// Font and size factor for page/section titles (pixel font in the Default theme).
    title_font: Font,
    title_scale: f32,
    /// 90s-style raised buttons (hard drop shadow) in the Default theme.
    bevel: bool,
    /// Color of the main Start button.
    key_accent: Color,
    key_accent_text: Color,
    /// Picture shown instead of `brand_icon` (Default and Terminal themes).
    mark: Mark,
    /// Color of "Clicker" in the header logo.
    logo_accent: Color,
    /// Windows 95 style gray boxed buttons in the title bar.
    classic_titlebar: bool,
    /// Text on the selected menu item.
    active_nav_text: Color,
}

#[derive(Clone, Copy, PartialEq)]
enum Mark {
    Glyph,
    AppIcon,
    Monitor,
}

/// Builds a palette. `mono` = monospace fonts for headings and body.
#[allow(clippy::too_many_arguments)]
const fn palette(
    [app_bg, sidebar_bg, panel_bg, header_bg, footer_bg, border_color]: [Color; 6],
    [accent, accent_text, active_nav_bg, active_nav_border]: [Color; 4],
    [text_primary, text_heading, text_muted, input_bg]: [Color; 4],
    radius: f32,
    border_width: f32,
    brand_icon: &'static str,
    mono: bool,
) -> ThemePalette {
    let font = if mono { Font::MONOSPACE } else { Font::DEFAULT };
    ThemePalette {
        app_bg,
        sidebar_bg,
        panel_bg,
        header_bg,
        footer_bg,
        border_color,
        accent,
        accent_text,
        active_nav_bg,
        active_nav_border,
        text_primary,
        text_heading,
        text_muted,
        input_bg,
        radius,
        border_width,
        brand_icon,
        heading_font: font,
        body_font: font,
        title_font: font,
        title_scale: 1.0,
        bevel: false,
        key_accent: accent,
        key_accent_text: accent_text,
        mark: Mark::Glyph,
        logo_accent: AMBER,
        classic_titlebar: false,
        active_nav_text: accent_text,
    }
}

/// Windows 95: raised gray buttons everywhere, including the title bar.
const fn classic_95(base: ThemePalette) -> ThemePalette {
    ThemePalette { bevel: true, classic_titlebar: true, key_accent_text: BLACK, active_nav_text: WHITE, ..base }
}

/// Pixel font bundled in assets/ and loaded in main.rs (headings only; it has no Arabic,
/// so Arabic titles fall back to the system font).
pub const PIXEL_FONT: Font = Font::with_name("VT323");
const AMBER: Color = rgb(1.0, 0.69, 0.0);

/// The Default theme with its retro touch: pixel titles, raised buttons, amber Start.
const fn retro_default(base: ThemePalette) -> ThemePalette {
    ThemePalette {
        title_font: PIXEL_FONT,
        title_scale: 1.35,
        bevel: true,
        radius: 3.0,
        key_accent: AMBER,
        key_accent_text: rgb(0.10, 0.07, 0.0),
        mark: Mark::AppIcon,
        ..base
    }
}

/// The app icon (anime girl with a mouse), 128x128 RGBA, decoded once.
static APP_ICON: std::sync::LazyLock<image::Handle> =
    std::sync::LazyLock::new(|| image::Handle::from_rgba(128, 128, &include_bytes!("../../assets/icon_128.rgba")[..]));
/// Pixel mouse pointer shown in every theme's title bar, 11x17 RGBA.
static CURSOR_ICON: std::sync::LazyLock<image::Handle> =
    std::sync::LazyLock::new(|| image::Handle::from_rgba(11, 17, &include_bytes!("../../assets/cursor.rgba")[..]));
/// Green CRT monitor for the Terminal theme, 128x128 RGBA.
static MONITOR_ICON: std::sync::LazyLock<image::Handle> = std::sync::LazyLock::new(|| {
    image::Handle::from_rgba(128, 128, &include_bytes!("../../assets/terminal_128.rgba")[..])
});

/// The theme's mark: the app icon in the Default theme, the theme's glyph elsewhere.
fn brand_mark<'a>(p: ThemePalette, size: f32, glyph_size: f32, color: Color) -> Element<'a, Message> {
    let picture = |h: &image::Handle| image(h.clone()).width(size).height(size).into();
    match p.mark {
        Mark::AppIcon => picture(&APP_ICON),
        // The monitor is drawn a bit smaller than the app icon, like the other glyphs.
        Mark::Monitor => image(MONITOR_ICON.clone()).width(size * 0.8).height(size * 0.8).into(),
        Mark::Glyph => text(p.brand_icon).size(glyph_size).color(color).into(),
    }
}

/// Small one-color mark left of the header logo: the theme's glyph in white
/// (the Default theme uses ❖ here; its picture stays under the menu).
fn header_mark<'a>(p: ThemePalette) -> Element<'a, Message> {
    match p.mark {
        Mark::Monitor => image(MONITOR_ICON.clone()).width(26.0).height(26.0).into(),
        Mark::AppIcon => text("❖").size(24.0).color(WHITE).into(),
        Mark::Glyph => text(p.brand_icon).size(24.0).color(WHITE).into(),
    }
}

/// Hard bottom-right shadow that makes a button look raised; gone while pressed.
fn bevel_shadow(p: ThemePalette, status: button::Status) -> Shadow {
    if p.bevel && !matches!(status, button::Status::Pressed) {
        Shadow { color: rgba(0.0, 0.0, 0.0, 0.6), offset: Vector::new(2.0, 2.0), blur_radius: 0.0 }
    } else {
        Shadow::default()
    }
}

// Rows: [app, sidebar, panel, header, footer, border]
//       [accent, accent text, active nav bg, active nav border]
//       [text, heading, muted, input bg], radius, border width, icon, monospace
#[rustfmt::skip]
const PALETTES: [ThemePalette; 8] = [
    // Win10Modern (Default)
    retro_default(palette([rgb(0.11, 0.13, 0.16), rgb(0.14, 0.16, 0.20), rgb(0.17, 0.20, 0.25), rgb(0.09, 0.22, 0.38), rgb(0.13, 0.15, 0.19), rgb(0.28, 0.33, 0.41)],
            [rgb(0.0, 0.47, 0.84), WHITE, rgb(0.0, 0.47, 0.84), rgb(0.45, 0.76, 1.0)],
            [rgb(0.94, 0.96, 0.99), rgb(0.48, 0.78, 1.0), rgba(0.75, 0.80, 0.88, 0.82), rgb(0.08, 0.10, 0.13)],
            6.0, 1.5, "❖", false)),
    // Windows 95: gray raised buttons, navy title bar, white fields.
    classic_95(palette([rgb(0.75, 0.75, 0.75), rgb(0.75, 0.75, 0.75), rgb(0.75, 0.75, 0.75), rgb(0.0, 0.0, 0.50), rgb(0.75, 0.75, 0.75), rgb(0.50, 0.50, 0.50)],
            [rgb(0.75, 0.75, 0.75), BLACK, rgb(0.0, 0.0, 0.50), WHITE],
            [BLACK, rgb(0.0, 0.0, 0.50), rgba(0.25, 0.25, 0.25, 0.85), WHITE],
            0.0, 1.5, "⊞", false)),
    // Futuristic
    palette([rgb(0.03, 0.06, 0.12), rgb(0.05, 0.09, 0.17), rgb(0.07, 0.13, 0.23), rgb(0.04, 0.16, 0.29), rgb(0.04, 0.08, 0.15), rgb(0.0, 0.78, 0.92)],
            [rgb(0.0, 0.86, 0.96), rgb(0.02, 0.06, 0.12), rgb(0.0, 0.76, 0.88), rgb(0.65, 0.98, 1.0)],
            [rgb(0.88, 0.98, 1.0), rgb(0.15, 0.92, 1.0), rgba(0.62, 0.84, 0.92, 0.80), rgb(0.02, 0.05, 0.10)],
            4.0, 1.5, "⌬", true),
    // Sakura
    ThemePalette { logo_accent: rgb(0.70, 0.12, 0.40), ..palette([rgb(0.99, 0.89, 0.93), rgb(0.98, 0.83, 0.90), rgb(1.0, 0.93, 0.96), rgb(0.96, 0.68, 0.80), rgb(0.98, 0.84, 0.90), rgb(0.94, 0.56, 0.73)],
            [rgb(0.95, 0.52, 0.71), rgb(0.24, 0.06, 0.14), rgb(0.95, 0.52, 0.71), rgb(0.68, 0.18, 0.40)],
            [rgb(0.28, 0.08, 0.17), rgb(0.64, 0.14, 0.36), rgba(0.45, 0.16, 0.29, 0.85), rgb(1.0, 0.97, 0.99)],
            14.0, 1.5, "🌸", false) },
    // PacMan
    palette([rgb(0.04, 0.04, 0.10), rgb(0.06, 0.06, 0.16), rgb(0.08, 0.08, 0.22), rgb(0.07, 0.07, 0.28), rgb(0.05, 0.05, 0.14), rgb(0.13, 0.13, 0.88)],
            [rgb(1.0, 0.84, 0.0), rgb(0.05, 0.05, 0.10), rgb(1.0, 0.84, 0.0), rgb(1.0, 0.96, 0.4)],
            [rgb(0.95, 0.96, 1.0), rgb(1.0, 0.85, 0.05), rgba(0.78, 0.82, 0.98, 0.78), rgb(0.02, 0.02, 0.08)],
            6.0, 2.0, "ᗧ", true),
    // HatsuneMiku
    palette([rgb(0.08, 0.14, 0.16), rgb(0.10, 0.18, 0.21), rgb(0.12, 0.22, 0.25), rgb(0.07, 0.56, 0.58), rgb(0.09, 0.17, 0.20), rgb(0.22, 0.82, 0.80)],
            [rgb(0.95, 0.34, 0.62), WHITE, rgb(0.22, 0.82, 0.80), rgb(0.95, 0.34, 0.62)],
            [rgb(0.92, 0.99, 0.99), rgb(0.32, 0.92, 0.89), rgba(0.80, 0.93, 0.93, 0.78), rgb(0.06, 0.12, 0.14)],
            10.0, 1.5, "♪", false),
    // Vaporwave
    palette([rgb(0.12, 0.05, 0.22), rgb(0.16, 0.07, 0.29), rgb(0.20, 0.09, 0.35), rgb(0.32, 0.09, 0.44), rgb(0.14, 0.06, 0.25), rgb(0.96, 0.32, 0.72)],
            [rgb(0.18, 0.92, 0.94), rgb(0.08, 0.04, 0.16), rgb(0.96, 0.32, 0.72), rgb(0.18, 0.92, 0.94)],
            [rgb(0.98, 0.92, 1.0), rgb(0.25, 0.95, 0.97), rgba(0.90, 0.80, 0.99, 0.78), rgb(0.10, 0.04, 0.19)],
            8.0, 2.0, "◈", true),
    // Terminal (old green CRT terminal; scanlines are drawn by `scanlines`)
    ThemePalette { mark: Mark::Monitor, logo_accent: rgb(0.20, 1.0, 0.45), ..palette([rgb(0.02, 0.04, 0.02), rgb(0.03, 0.06, 0.03), rgb(0.04, 0.08, 0.04), rgb(0.02, 0.11, 0.05), rgb(0.03, 0.06, 0.03), rgb(0.15, 0.75, 0.30)],
            [rgb(0.20, 1.0, 0.45), rgb(0.0, 0.08, 0.02), rgb(0.20, 1.0, 0.45), rgb(0.70, 1.0, 0.80)],
            [rgb(0.55, 1.0, 0.65), rgb(0.25, 1.0, 0.50), rgba(0.40, 0.80, 0.50, 0.80), rgb(0.0, 0.03, 0.01)],
            2.0, 1.5, "▮", true) },
];

fn palette_for(choice: ThemeChoice) -> ThemePalette {
    PALETTES[choice as usize]
}

/// (tip text, tip caption) shown on the dashboard and theme page.
fn tip_for(seed: u8, tr: &'static I18n) -> (&'static str, &'static str) {
    tr.tips[seed as usize % tr.tips.len()]
}

fn theme_name(theme: ThemeChoice, tr: &I18n) -> &'static str {
    match theme {
        ThemeChoice::Win10Modern => tr.theme_default,
        ThemeChoice::Windows95 => tr.theme_win95,
        ThemeChoice::Futuristic => tr.theme_futuristic,
        ThemeChoice::Sakura => tr.theme_sakura,
        ThemeChoice::PacMan => tr.theme_pacman,
        ThemeChoice::HatsuneMiku => tr.theme_miku,
        ThemeChoice::Vaporwave => tr.theme_vaporwave,
        ThemeChoice::Terminal => tr.theme_terminal,
    }
}

fn tone_color(theme: ThemeChoice, tone: StatusTone) -> Color {
    use ThemeChoice::{Sakura, Windows95};
    match (tone, theme) {
        (StatusTone::Running, Windows95) => rgb(0.05, 0.50, 0.14),
        (StatusTone::Running, Sakura) => rgb(0.08, 0.54, 0.24),
        (StatusTone::Running, _) => rgb(0.18, 0.88, 0.38),
        (StatusTone::Standby, Windows95) => rgb(0.66, 0.42, 0.0),
        (StatusTone::Standby, Sakura) => rgb(0.62, 0.14, 0.36),
        (StatusTone::Standby, _) => rgb(0.96, 0.78, 0.12),
        (StatusTone::Alert, Windows95) => rgb(0.76, 0.08, 0.10),
        (StatusTone::Alert, Sakura) => rgb(0.78, 0.08, 0.24),
        (StatusTone::Alert, _) => rgb(0.95, 0.22, 0.24),
    }
}

// ------------------------------------------------------------------ small widget helpers

fn border(color: Color, width: f32, radius: f32) -> Border {
    Border { color, width, radius: radius.into() }
}

fn hovered(status: button::Status) -> bool {
    matches!(status, button::Status::Hovered | button::Status::Pressed)
}

/// Text in the theme's body font.
fn label<'a>(p: ThemePalette, content: impl IntoFragment<'a>, size: f32, color: Color) -> Text<'a> {
    text(content).size(size).font(p.body_font).color(color)
}

fn section_heading<'a>(p: ThemePalette, icon: &str, title: &str, size: f32) -> Element<'a, Message> {
    text(format!("{icon} {title}")).size(size * p.title_scale).font(p.title_font).color(p.text_heading).into()
}

fn styled_container<'a>(
    p: ThemePalette,
    bg: Color,
    border_col: Color,
    border_w: f32,
    content: impl Into<Element<'a, Message>>,
) -> Element<'a, Message> {
    container(content)
        .style(move |_: &Theme| container::Style {
            background: Some(Background::Color(bg)),
            border: border(border_col, border_w, p.radius),
            ..Default::default()
        })
        .into()
}

/// A standard card: padded column on the panel background.
fn panel<'a>(p: ThemePalette, content: Column<'a, Message>) -> Element<'a, Message> {
    styled_container(p, p.panel_bg, p.border_color, p.border_width, content.spacing(8).padding(14).width(Fill))
}

/// A small heading above a widget (used for the columns of the action editor).
fn field<'a>(p: ThemePalette, title: &'a str, widget: impl Into<Element<'a, Message>>) -> Element<'a, Message> {
    column![label(p, title, 11.5, p.text_heading), widget.into()].spacing(2).into()
}

/// Puts `content` in the middle `portion` of a row with 1-part gaps on each side.
fn centered<'a>(content: Element<'a, Message>, portion: u16) -> Element<'a, Message> {
    let gap = || Space::new().width(Length::FillPortion(1));
    row![gap(), container(content).width(Length::FillPortion(portion)).align_x(Alignment::Center), gap()]
        .width(Fill)
        .align_y(Alignment::Center)
        .into()
}

fn accent_button<'a>(p: ThemePalette, text_label: impl IntoFragment<'a>, msg: Message) -> button::Button<'a, Message> {
    button(label(p, text_label, 14.5, p.accent_text)).on_press(msg).padding([7.5, 13.0]).style(
        move |_: &Theme, status| button::Style {
            background: Some(Background::Color(if hovered(status) { Color { a: 0.88, ..p.accent } } else { p.accent })),
            text_color: p.accent_text,
            border: border(p.border_color, p.border_width, p.radius),
            shadow: bevel_shadow(p, status),
            ..Default::default()
        },
    )
}

fn start_stop_button<'a>(
    p: ThemePalette,
    is_running: bool,
    text_label: String,
    msg: Message,
) -> button::Button<'a, Message> {
    let (base, hover, fg, edge) = if is_running {
        (rgb(0.11, 0.68, 0.30), rgb(0.15, 0.78, 0.36), WHITE, rgb(0.75, 1.0, 0.82))
    } else {
        (p.key_accent, Color { a: 0.90, ..p.key_accent }, p.key_accent_text, p.active_nav_border)
    };
    button(text(text_label).size(15.5).font(p.heading_font).color(fg)).on_press(msg).padding([9.0, 20.0]).style(
        move |_: &Theme, status| button::Style {
            background: Some(Background::Color(if hovered(status) { hover } else { base })),
            text_color: fg,
            border: border(edge, p.border_width + 1.0, (p.radius + 2.0).max(4.0)),
            shadow: bevel_shadow(p, status),
            ..Default::default()
        },
    )
}

fn nav_button<'a>(p: ThemePalette, icon: &str, title: &str, active: bool, msg: Message) -> button::Button<'a, Message> {
    let marker = if active { "▸" } else { " " };
    button(text(format!("{marker} {icon} {title}")).size(14.5).font(p.body_font))
        .on_press(msg)
        .width(Fill)
        .padding([8.5, 11.0])
        .style(move |_: &Theme, status| {
            let (bg, fg, edge) = if active {
                (p.active_nav_bg, p.active_nav_text, border(p.active_nav_border, p.border_width + 1.0, p.radius))
            } else {
                let lift = |c: f32| (c + if hovered(status) { 0.08 } else { 0.0 }).min(1.0);
                let bg = Color { r: lift(p.panel_bg.r), g: lift(p.panel_bg.g), b: lift(p.panel_bg.b), ..p.panel_bg };
                (bg, p.text_primary, border(p.border_color, 1.0, p.radius))
            };
            button::Style {
                background: Some(Background::Color(bg)),
                text_color: fg,
                border: edge,
                shadow: bevel_shadow(p, status),
                ..Default::default()
            }
        })
}

/// Text input in the theme colors. When `enabled` is false it is dimmed and read-only
/// (no `on_input`, so iced does not let the user focus or type in it).
fn themed_input<'a>(
    p: ThemePalette,
    placeholder: &str,
    value: &str,
    enabled: bool,
    on_input: impl Fn(String) -> Message + 'a,
) -> text_input::TextInput<'a, Message> {
    let fade = move |c: Color| {
        if enabled { c } else { Color { a: c.a * 0.35, ..c } }
    };
    let input =
        text_input(placeholder, value).size(14.5).font(p.body_font).padding([6.5, 9.5]).style(move |_: &Theme, _| {
            text_input::Style {
                background: Background::Color(fade(p.input_bg)),
                border: border(fade(p.border_color), p.border_width, p.radius),
                icon: fade(p.text_primary),
                placeholder: fade(p.text_muted),
                value: fade(p.text_primary),
                selection: fade(p.accent),
            }
        });
    if enabled { input.on_input(on_input) } else { input }
}

/// Small button with a thin accent outline (used for the Tutorial button).
fn outline_button<'a>(p: ThemePalette, text_label: &'a str, msg: Message) -> button::Button<'a, Message> {
    button(label(p, text_label, 12.5, p.text_heading)).on_press(msg).padding([4.0, 10.0]).style(
        move |_: &Theme, status| button::Style {
            background: hovered(status).then_some(Background::Color(Color { a: 0.15, ..p.accent })),
            text_color: p.text_heading,
            border: border(p.accent, 1.5, p.radius.min(6.0)),
            ..Default::default()
        },
    )
}

/// Vertical scroll area with a themed scrollbar on the right.
fn scroll_area<'a>(p: ThemePalette, content: Element<'a, Message>) -> Element<'a, Message> {
    scrollable(content)
        .spacing(6)
        .height(Fill)
        .style(move |theme: &Theme, status| {
            let mut style = scrollable::default(theme, status);
            let rail = &mut style.vertical_rail;
            rail.background = Some(Background::Color(p.input_bg));
            rail.border = border(p.border_color, 1.0, p.radius.min(4.0));
            rail.scroller.background = Background::Color(p.accent);
            rail.scroller.border = border(p.accent, 0.0, p.radius.min(4.0));
            style
        })
        .into()
}

fn red_button<'a>(p: ThemePalette, text_label: &'a str, armed: bool, msg: Message) -> button::Button<'a, Message> {
    let (base, hover, edge, width) = if armed {
        (rgb(0.95, 0.12, 0.12), rgb(1.0, 0.22, 0.22), rgb(1.0, 0.85, 0.20), 2.5)
    } else {
        (rgb(0.76, 0.14, 0.14), rgb(0.86, 0.18, 0.18), rgb(0.55, 0.05, 0.05), 1.0)
    };
    button(text(text_label).size(13.5).font(p.body_font)).on_press(msg).padding([7.5, 11.5]).style(
        move |_: &Theme, status| button::Style {
            background: Some(Background::Color(if hovered(status) { hover } else { base })),
            text_color: WHITE,
            border: border(edge, width, 4.0),
            shadow: bevel_shadow(p, status),
            ..Default::default()
        },
    )
}

fn action_count<'a>(p: ThemePalette, count: usize, suffix: &str) -> Text<'a> {
    label(p, format!("{count} {suffix}"), 12.5, p.text_muted)
}

fn target_label_for_handle(windows: &[WindowInfo], handle: Option<usize>, tr: &I18n) -> String {
    let Some(h) = handle else {
        return tr.target_all_selected.into();
    };
    match windows.iter().find(|w| w.handle == h) {
        Some(w) => format!("{} ({h})", w.title.chars().take(12).collect::<String>()),
        None => format!("{} ({h})", tr.target_prefix),
    }
}

// ------------------------------------------------------------------ main layout

pub fn view(state: &RetroClick) -> Element<'_, Message> {
    let p = palette_for(state.selected_theme);
    let tr = i18n::t(state.language);

    // Dhikr box: the right 70% of the header, blinking softly.
    let (dhikr_ar, dhikr_en) = DHIKR_PHRASES[state.dhikr_index % DHIKR_PHRASES.len()];
    let (alpha, spark) = if state.dhikr_blink_on { (1.0, "✦") } else { (0.35, "✧") };
    let dhikr_box = container(
        column![
            label(p, format!("{spark} {dhikr_ar} {spark}"), 13.5, rgba(1.0, 0.93, 0.38, alpha)),
            label(p, dhikr_en, 11.5, rgba(0.95, 0.97, 1.0, alpha)),
        ]
        .spacing(2)
        .align_x(Alignment::End),
    )
    .width(Fill)
    .height(52.0)
    .align_x(Alignment::End)
    .align_y(Alignment::Center);

    let header = styled_container(
        p,
        p.header_bg,
        p.border_color,
        p.border_width,
        row![
            container(
                // Theme mark in one plain color, then the text logo in the pixel font:
                // "Retro" white, "Clicker" in the theme's logo color.
                row![
                    header_mark(p),
                    iced::widget::rich_text::<(), _, _, _>([
                        iced::widget::span("Retro").font(PIXEL_FONT).size(32.0).color(WHITE),
                        iced::widget::span("Clicker").font(PIXEL_FONT).size(32.0).color(p.logo_accent),
                        // Version, small and faint, sitting on the logo's baseline (lower right).
                        iced::widget::span(concat!(" v", env!("CARGO_PKG_VERSION")))
                            .font(PIXEL_FONT)
                            .size(15.0)
                            .color(Color { a: 0.45, ..WHITE }),
                    ])
                ]
                .spacing(10)
                .align_y(Alignment::Center)
            )
            .width(Length::FillPortion(30)),
            container(dhikr_box).width(Length::FillPortion(70)).align_x(Alignment::End),
        ]
        .spacing(12)
        .align_y(Alignment::Center)
        .padding([13.0, 16.0]),
    );

    let nav = |icon, title, page| nav_button(p, icon, title, state.page == page, Message::Nav(page));
    let sidebar = styled_container(
        p,
        p.sidebar_bg,
        p.border_color,
        p.border_width,
        column![
            section_heading(p, "☰", tr.menu, 13.5),
            nav("◼", tr.nav_dashboard, Page::Dashboard),
            nav("≡", tr.nav_sequences, Page::Sequences),
            nav("❐", tr.nav_windows, Page::Windows),
            // A small gap sets the work pages apart from Themes and Settings.
            Space::new().height(4.0),
            nav("◈", tr.nav_themes, Page::Themes),
            nav("⚙", tr.nav_settings, Page::Settings),
        ]
        .spacing(9)
        .padding(14)
        .width(204.0),
    );
    // Current theme's icon, centered in the free space under the menu.
    // Windows 95's accent is the same gray as the sidebar, so its mark uses the heading navy.
    let badge_color = if p.classic_titlebar { p.text_heading } else { p.accent };
    let theme_badge = brand_mark(p, 104.0, 64.0, badge_color);
    let sidebar = column![sidebar, Space::new().height(Fill), theme_badge, Space::new().height(Fill)]
        .width(204.0)
        .align_x(Alignment::Center);

    let divider = rule::vertical(2).style(move |_: &Theme| rule::Style {
        color: p.border_color,
        radius: 0.0.into(),
        fill_mode: rule::FillMode::Full,
        snap: true,
    });

    // Every page except the dashboard (which fits the window) can scroll.
    let page = match state.page {
        Page::Dashboard => dashboard(state, p, tr),
        Page::Sequences => scroll_area(p, sequence_editor(state, p, tr)),
        Page::Windows => scroll_area(p, window_manager(state, p, tr)),
        Page::Themes => scroll_area(p, theme_gallery(state, p, tr)),
        Page::Settings => scroll_area(p, settings_view(state, p, tr)),
    };
    let page_bg = move |_: &Theme| container::Style {
        background: Some(Background::Color(p.app_bg)),
        text_color: Some(p.text_primary),
        ..Default::default()
    };
    let content = container(page).padding([12.0, 16.0]).width(Fill).height(Fill).style(page_bg);

    let tone = state.status_tone();
    let tone_col = tone_color(state.selected_theme, tone);
    let dot = match tone {
        StatusTone::Running => "●",
        StatusTone::Standby => "◐",
        StatusTone::Alert => "◉",
    };
    let footer = container(
        row![text(dot).size(15.5).color(tone_col), label(p, &state.status, 13.5, tone_col)]
            .spacing(8)
            .align_y(Alignment::Center),
    )
    .padding([9.5, 14.0])
    .width(Fill)
    .style(move |_: &Theme| container::Style {
        background: Some(Background::Color(p.footer_bg)),
        border: border(tone_col, p.border_width, p.radius),
        ..Default::default()
    });

    let body = container(column![header, row![sidebar, divider, content].height(Fill), footer].height(Fill))
        .padding(iced::Padding { top: 6.0, ..iced::Padding::new(8.0) })
        .width(Fill)
        .height(Fill)
        .style(page_bg);
    let main = column![title_bar(p, tr, crate::app::TITLE_QUIPS[state.quip_index]), body];

    let mut layers = stack![main];
    if state.show_tutorial {
        layers = layers.push(tutorial_box(p, tr));
    }
    // On top of everything else on the first launch.
    if state.show_welcome {
        layers = layers.push(welcome_box(p, tr));
    }
    if state.show_close_prompt {
        layers = layers.push(close_prompt(p, tr));
    }
    if state.selected_theme == ThemeChoice::Terminal {
        layers = layers.push(scanlines());
    }
    layers.into()
}

/// Static CRT scanlines over the whole window (Terminal theme). Thin dark lines that
/// ignore the mouse, so everything under them still works; nothing is animated.
fn scanlines<'a>() -> Element<'a, Message> {
    const LINES: usize = crate::app::WINDOW_SIZE.1 as usize / 3;
    let line = || {
        container(Space::new())
            .width(Fill)
            .height(1.0)
            .style(|_: &Theme| container::Style {
                background: Some(Background::Color(rgba(0.0, 0.0, 0.0, 0.28))),
                ..Default::default()
            })
            .into()
    };
    column((0..LINES).map(|_| line())).spacing(2).into()
}

/// The app's own title bar (the Windows one is turned off): drag it to move the window.
fn title_bar<'a>(p: ThemePalette, tr: &'static I18n, quip: &'a str) -> Element<'a, Message> {
    let bar_button = |icon: &'a str, tip: &'a str, msg: Message, danger: bool| {
        let btn: Element<'a, Message> = if p.classic_titlebar {
            // Windows 95: small raised gray boxes with black glyphs.
            let b = button(container(text(icon).size(12.0).color(BLACK)).center(Fill))
                .on_press(msg)
                .width(24.0)
                .height(20.0)
                .padding(0)
                .style(move |_: &Theme, status| button::Style {
                    background: Some(Background::Color(rgb(0.75, 0.75, 0.75))),
                    text_color: BLACK,
                    border: border(WHITE, 1.0, 0.0),
                    shadow: bevel_shadow(p, status),
                    ..Default::default()
                });
            container(b).padding([0.0, 2.0]).center_y(Fill).into()
        } else {
            // White on the header color, like the header's own title, so every theme reads well.
            button(container(text(icon).size(15.0).color(WHITE)).center(Fill))
                .on_press(msg)
                .width(46.0)
                .height(Fill)
                .padding(0)
                .style(move |_: &Theme, status| button::Style {
                    background: hovered(status).then_some(Background::Color(if danger {
                        rgb(0.85, 0.15, 0.17)
                    } else {
                        rgba(1.0, 1.0, 1.0, 0.22)
                    })),
                    text_color: WHITE,
                    ..Default::default()
                })
                .into()
        };
        let tip_box = container(label(p, tip, 12.0, p.text_primary)).padding([4.0, 8.0]).style(move |_: &Theme| {
            container::Style {
                background: Some(Background::Color(p.panel_bg)),
                border: border(p.border_color, 1.0, 6.0),
                ..Default::default()
            }
        });
        tooltip(btn, tip_box, tooltip::Position::Bottom)
    };
    let title = mouse_area(
        container(
            row![
                image(CURSOR_ICON.clone()).width(11.0).height(17.0).filter_method(image::FilterMethod::Nearest),
                text(quip).size(13.0 * p.title_scale).font(p.title_font).color(WHITE)
            ]
            .spacing(8)
            .align_y(Alignment::Center),
        )
        .padding([0.0, 14.0])
        .center_y(Fill)
        .width(Fill),
    )
    .on_press(Message::DragWindow);

    container(
        row![
            title,
            bar_button("—", tr.title_min_taskbar, Message::MinimizeToTaskbar, false),
            bar_button("▾", tr.title_min_tray, Message::MinimizeToTray, false),
            bar_button("✕", tr.title_close, Message::HandleWindowCloseRequested, true),
        ]
        .height(Fill),
    )
    .height(34.0)
    .width(Fill)
    .style(move |_: &Theme| container::Style {
        background: Some(Background::Color(p.header_bg)),
        border: Border { color: p.border_color, width: 0.0, radius: 0.0.into() },
        ..Default::default()
    })
    .into()
}

/// Asked on the first close: minimize to the tray or exit. Saved, and changeable in Settings.
fn close_prompt<'a>(p: ThemePalette, tr: &'static I18n) -> Element<'a, Message> {
    let card = styled_container(
        p,
        p.panel_bg,
        p.accent,
        2.0,
        column![
            row![
                label(p, tr.close_prompt_title, 18.0, p.text_heading).width(Fill),
                red_button(p, "✕", false, Message::DismissClosePrompt).padding([3.0, 9.0]),
            ]
            .align_y(Alignment::Center),
            label(p, tr.close_prompt_text, 14.0, p.text_primary),
            row![
                accent_button(p, format!("▾ {}", tr.close_choice_tray), Message::ChooseCloseAction(true)),
                red_button(p, tr.close_choice_exit, false, Message::ChooseCloseAction(false)),
            ]
            .spacing(10),
            label(p, tr.close_prompt_note, 12.0, p.text_muted),
        ]
        .spacing(14)
        .padding(20)
        .width(440.0),
    );
    // A dimmed backdrop that swallows clicks to the app behind it.
    opaque(container(card).center(Fill).style(|_: &Theme| container::Style {
        background: Some(Background::Color(rgba(0.0, 0.0, 0.0, 0.55))),
        ..Default::default()
    }))
}

/// A dimmed backdrop over the whole window that swallows every click, with `card`
/// in the middle. Used by the welcome note and the tutorial: nothing behind them can be
/// clicked until they are closed.
fn modal<'a>(card: impl Into<Element<'a, Message>>) -> Element<'a, Message> {
    opaque(container(card).center(Fill).style(|_: &Theme| container::Style {
        background: Some(Background::Color(rgba(0.0, 0.0, 0.0, 0.62))),
        ..Default::default()
    }))
}

/// Header strip of the welcome note and the tutorial (not draggable).
fn modal_header<'a>(p: ThemePalette, title: String, close: Message) -> Element<'a, Message> {
    container(
        row![
            text(title).size(16.5 * p.title_scale).font(p.title_font).color(WHITE).width(Fill),
            red_button(p, "✕", false, close).padding([2.0, 8.0]),
        ]
        .align_y(Alignment::Center),
    )
    .padding([9.0, 14.0])
    .width(Fill)
    .style(move |_: &Theme| container::Style {
        background: Some(Background::Color(p.header_bg)),
        ..Default::default()
    })
    .into()
}

/// The card of a modal: panel colors, accent border and a soft shadow.
fn modal_card<'a>(p: ThemePalette, content: impl Into<Element<'a, Message>>) -> Element<'a, Message> {
    container(content)
        .width(TUTORIAL_SIZE.0)
        .max_height(TUTORIAL_SIZE.1)
        .style(move |_: &Theme| container::Style {
            background: Some(Background::Color(p.panel_bg)),
            border: border(p.accent, 2.0, p.radius),
            shadow: Shadow { color: rgba(0.0, 0.0, 0.0, 0.5), offset: Vector::new(0.0, 6.0), blur_radius: 18.0 },
            ..Default::default()
        })
        .into()
}

/// "Title: text" lines with the title (up to the colon) in bold.
fn titled_lines<'a>(p: ThemePalette, lines: &'a [&'static str]) -> Column<'a, Message> {
    let bold = Font { weight: iced::font::Weight::Bold, ..p.body_font };
    column(lines.iter().map(|line| {
        let cut = line.find(['：', ':']).map_or(0, |i| i + line[i..].chars().next().map_or(0, char::len_utf8));
        let (title, rest) = line.split_at(cut);
        let span = |t: &'a str, font: Font| -> iced::widget::text::Span<'a, ()> {
            iced::widget::span(t).font(font).size(13.5).color(p.text_primary)
        };
        iced::widget::rich_text([span(title, bold), span(rest, p.body_font)]).into()
    }))
    .spacing(10)
}

/// Shown once, on the very first launch: what the app is, what it can't do, and that it is free.
fn welcome_box<'a>(p: ThemePalette, tr: &'static I18n) -> Element<'a, Message> {
    let limits = column(tr.welcome_limits.iter().map(|l| {
        row![label(p, "•", 13.5, p.accent), label(p, *l, 13.0, p.text_primary).width(Fill)].spacing(8).into()
    }))
    .spacing(6);
    let body = column![
        label(p, tr.welcome_intro, 14.5, p.text_primary),
        label(p, tr.welcome_limits_title, 15.0, p.text_heading),
        limits,
        // The "it's free" line is deliberately faint.
        container(label(p, tr.welcome_free, 12.0, Color { a: 0.6, ..p.text_muted }).align_x(Alignment::Center))
            .width(Fill)
            .center_x(Fill),
        container(accent_button(p, tr.welcome_ok, Message::CloseWelcome)).center_x(Fill),
    ]
    .spacing(14)
    .padding(18);
    modal(modal_card(
        p,
        column![modal_header(p, format!("👋 {}", tr.welcome_title), Message::CloseWelcome), scrollable(body)],
    ))
}

/// "How to use" box, in the middle of the window over a dimmed backdrop.
fn tutorial_box<'a>(p: ThemePalette, tr: &'static I18n) -> Element<'a, Message> {
    // English in every language, like the title-bar quips.
    let fun = text("Have fun!").size(22.0 * p.title_scale).font(p.title_font).color(p.accent);
    let body = column![
        titled_lines(p, &tr.tutorial_steps),
        container(fun).center_x(Fill),
        container(accent_button(p, tr.tutorial_close, Message::ToggleTutorial)).width(Fill).align_x(Alignment::End),
    ]
    .spacing(14)
    .padding(16);
    modal(modal_card(
        p,
        column![modal_header(p, format!("✥ {}", tr.tutorial_title), Message::ToggleTutorial), scrollable(body)],
    ))
}

// ------------------------------------------------------------------ dashboard

fn dashboard<'a>(state: &'a RetroClick, p: ThemePalette, tr: &'static I18n) -> Element<'a, Message> {
    let seq_name = if state.sequence_name.trim().is_empty() { tr.no_sequence } else { &state.sequence_name };
    let (mode_label, other_mode) = match state.run_mode {
        RunMode::Sequential => (tr.mode_one_by_one, RunMode::IndependentTimers),
        RunMode::IndependentTimers => (tr.mode_each_alone, RunMode::Sequential),
    };

    let minutes = state.duration_minutes.trim();
    let repeats = state.repeat_count.trim();
    let limit_display = match state.limit_mode {
        LimitMode::Repeats if !repeats.is_empty() => format!("×{repeats}"),
        LimitMode::Time if minutes == "0" => tr.unlimited_label.into(),
        LimitMode::Time if !minutes.is_empty() => format!("{minutes} {}", tr.duration_min_label),
        _ => tr.not_selected_label.into(),
    };

    let sequence_card = panel(
        p,
        column![
            section_heading(p, "≡", tr.sequence_card, 15.5),
            label(p, seq_name, 14.5, p.text_primary),
            action_count(p, state.actions.len(), tr.actions_count_suffix),
            accent_button(p, format!("☰ {}", tr.choose_sequence), Message::ChooseSequence),
        ],
    );
    let targets_card = panel(
        p,
        column![
            section_heading(p, "❐", tr.targets_card, 15.5),
            label(p, format!("{} {}", state.selected_windows.len(), tr.selected_suffix), 14.5, p.text_primary),
            label(p, format!("{}: {limit_display}", tr.duration_label), 14.5, p.text_primary),
            row![
                accent_button(p, format!("❐ {}", tr.windows_btn), Message::Nav(Page::Windows)),
                accent_button(p, format!("↻ {}", tr.refresh_btn), Message::RefreshWindows),
            ]
            .spacing(8),
        ],
    );

    let is_time = state.limit_mode == LimitMode::Time;
    // Radios, boxes and hint sit in columns of equal-height cells, so both boxes line up
    // whatever the label lengths in the current language.
    const CELL_H: f32 = 34.0;
    let cell = |e: Element<'a, Message>| container(e).height(CELL_H).align_y(Alignment::Center);
    let radio_cell = |mode, title| {
        cell(radio(title, mode, Some(state.limit_mode), Message::SelectLimitMode).size(14.0).text_size(12.5).into())
    };
    let input_cell = |mode, value, on_input: fn(String) -> Message| {
        cell(themed_input(p, "", value, state.limit_mode == mode && !state.is_running, on_input).width(86.0).into())
    };
    let hint_color = if is_time { p.text_heading } else { p.text_muted };
    let limits = row![
        column![
            radio_cell(LimitMode::Time, tr.limit_by_time_label),
            radio_cell(LimitMode::Repeats, tr.limit_by_repeats_label),
        ]
        .spacing(6),
        column![
            input_cell(LimitMode::Time, &state.duration_minutes, Message::SetDurationMinutes),
            input_cell(LimitMode::Repeats, &state.repeat_count, Message::SetRepeatCount),
        ]
        .spacing(6),
        cell(text(tr.zero_unlimited_hint).size(13.0).font(p.heading_font).color(hint_color).into()),
    ]
    .spacing(6)
    .align_y(Alignment::Start);

    let critical = state.countdown_is_critical();
    let (count_fg, count_edge, count_bg) = if critical {
        (rgb(1.0, 0.24, 0.26), rgb(0.95, 0.20, 0.24), rgba(0.75, 0.10, 0.14, 0.28))
    } else {
        (p.text_heading, p.border_color, p.input_bg)
    };
    let countdown = column![
        label(p, tr.countdown_label, 12.5, p.text_muted),
        styled_container(
            p,
            count_bg,
            count_edge,
            p.border_width,
            container(text(state.countdown_text()).size(15.5 * p.title_scale).font(p.title_font).color(count_fg))
                .padding([6.5, 12.0]),
        ),
    ]
    .spacing(4);

    let setup_card = panel(
        p,
        column![
            section_heading(p, "⚙", tr.pre_run_title, 15.5),
            row![
                column![
                    label(p, tr.run_mode_label, 12.5, p.text_muted),
                    accent_button(p, mode_label, Message::SetRunMode(other_mode)),
                ]
                .spacing(4),
                limits,
                Space::new().width(40.0),
                // A spacer under the box lifts it slightly above the row's center line.
                column![countdown, Space::new().height(36.0)],
            ]
            .spacing(14)
            .align_y(Alignment::Center),
        ],
    );

    let (verb, msg) = if state.is_running {
        (tr.stop_btn_prefix, Message::StopClicking)
    } else {
        (tr.start_btn_prefix, Message::StartClicking)
    };
    let exec_btn = start_stop_button(p, state.is_running, format!("{verb} ({})", state.hotkey_display()), msg);
    let exec_card = panel(
        p,
        column![
            section_heading(p, "▶", tr.execution_title, 15.5),
            container(exec_btn).width(Fill).align_x(Alignment::Center),
        ],
    );

    let (tip, caption) = tip_for(state.mascot_seed, tr);
    let tip_card = styled_container(
        p,
        p.panel_bg,
        p.accent,
        1.5,
        column![label(p, tip, 12.5, p.text_primary), label(p, caption, 10.5, p.text_muted)]
            .spacing(2)
            .align_x(Alignment::Center)
            .padding(8)
            .width(Fill),
    );

    column![
        row![
            section_heading(p, "◼", tr.dashboard_title, 24.0),
            Space::new().width(Fill),
            outline_button(p, tr.tutorial_btn, Message::ToggleTutorial),
        ]
        .align_y(Alignment::Center),
        row![
            container(sequence_card).width(Length::FillPortion(1)),
            container(targets_card).width(Length::FillPortion(1)),
        ]
        .spacing(12),
        setup_card,
        Space::new().height(10.0),
        centered(exec_card, 6),
        Space::new().height(Fill),
        centered(tip_card, 5),
    ]
    .spacing(10)
    .padding(4)
    .width(Fill)
    .height(Fill)
    .into()
}

// ------------------------------------------------------------------ settings

/// Shown in 3 rows of 4, English and Arabic first.
const LANGUAGES: [(&str, AppLanguage); 12] = [
    ("English", AppLanguage::English),
    ("العربية الفصحى", AppLanguage::Arabic),
    ("简体中文", AppLanguage::Mandarin),
    ("Español", AppLanguage::Spanish),
    ("Français", AppLanguage::French),
    ("Português", AppLanguage::Portuguese),
    ("Deutsch", AppLanguage::German),
    ("Русский", AppLanguage::Russian),
    ("日本語", AppLanguage::Japanese),
    ("한국어", AppLanguage::Korean),
    ("हिन्दी", AppLanguage::Hindi),
    ("Bahasa Indonesia", AppLanguage::Indonesian),
];

fn settings_view<'a>(state: &'a RetroClick, p: ThemePalette, tr: &'static I18n) -> Element<'a, Message> {
    let hint = |s| label(p, s, 12.5, p.text_muted);
    let hotkey_row = |title: &str, shown: String, capture: KeyCapture, which: Hotkey| {
        let edit = if state.capturing_key == Some(capture) { tr.hotkey_listening_btn } else { tr.hotkey_edit_btn };
        row![
            text(format!("{title}: {shown}")).size(14.5).font(p.heading_font).color(p.text_primary).width(260.0),
            accent_button(p, edit, Message::BeginEditHotkey(capture)),
            accent_button(p, tr.hotkey_default_btn, Message::ResetDefaultHotkey(which)),
        ]
        .spacing(10)
        .align_y(Alignment::Center)
    };
    let hotkey_card = panel(
        p,
        column![
            section_heading(p, "⌨", tr.hotkey_section, 15.0),
            hotkey_row(tr.hotkey_label, state.hotkey_display(), KeyCapture::StartHotkey, Hotkey::StartStop),
            hint(tr.hotkey_hint),
            hotkey_row(tr.record_hotkey_label, state.record_hotkey_display(), KeyCapture::RecordHotkey, Hotkey::Record),
            hint(tr.record_hotkey_hint),
        ],
    );

    let tray_card = panel(
        p,
        column![
            section_heading(p, "📌", tr.tray_section, 15.0),
            checkbox(state.minimize_to_tray_on_close)
                .label(tr.minimize_to_tray_label)
                .on_toggle(|_| Message::ToggleMinimizeToTrayOnClose),
            hint(tr.tray_hint),
        ],
    );

    let mut backup = column![
        section_heading(p, "💾", tr.backup_section, 15.0),
        row![
            accent_button(p, tr.export_btn, Message::ExportSequences),
            accent_button(p, tr.import_btn, Message::RequestImportSequences),
        ]
        .spacing(10),
        hint(tr.file_dialog_hint),
    ];
    if state.show_import_overwrite_warning {
        backup = backup.push(styled_container(
            p,
            rgba(0.65, 0.08, 0.12, 0.24),
            rgb(0.95, 0.22, 0.24),
            1.5,
            column![
                text(tr.import_warning_title).size(14.5).font(p.heading_font).color(rgb(1.0, 0.30, 0.32)),
                label(p, tr.import_warning_desc, 13.0, p.text_primary),
                row![
                    red_button(p, tr.confirm_replace_btn, true, Message::ConfirmImportAndReplaceSequences)
                        .padding([7.5, 12.0]),
                    accent_button(p, tr.cancel_btn, Message::CancelImportSequences),
                ]
                .spacing(8),
            ]
            .spacing(6)
            .padding(10)
            .width(Fill),
        ));
    }

    // Equal-width buttons; the current language is shown inverted (outlined, with ✓)
    // so it stands out in every theme.
    let lang_row = |langs: &[(&'static str, AppLanguage)]| {
        row(langs.iter().map(|&(name, lang)| {
            let current = state.language == lang;
            let text_label = if current { format!("✓ {name}") } else { name.to_string() };
            let fg = if current { p.text_heading } else { p.accent_text };
            button(container(label(p, text_label, 14.5, fg)).center_x(Fill))
                .on_press(Message::SetLanguage(lang))
                .width(Fill)
                .padding([7.5, 8.0])
                .style(move |_: &Theme, status| button::Style {
                    background: Some(Background::Color(if current {
                        p.input_bg
                    } else if hovered(status) {
                        Color { a: 0.88, ..p.accent }
                    } else {
                        p.accent
                    })),
                    text_color: fg,
                    border: border(
                        if current { p.accent } else { p.border_color },
                        if current { 2.5 } else { p.border_width },
                        p.radius,
                    ),
                    shadow: if current { Shadow::default() } else { bevel_shadow(p, status) },
                    ..Default::default()
                })
                .into()
        }))
        .spacing(8)
    };
    let lang_card = panel(
        p,
        column![
            section_heading(p, "🌐", tr.language_section, 15.0),
            lang_row(&LANGUAGES[..4]),
            lang_row(&LANGUAGES[4..8]),
            lang_row(&LANGUAGES[8..])
        ],
    );

    column![section_heading(p, "⚙", tr.settings_title, 24.0), tray_card, hotkey_card, lang_card, panel(p, backup),]
        .spacing(10)
        .padding(4)
        .width(Fill)
        .into()
}

// ------------------------------------------------------------------ sequences

fn load_picker_view<'a>(state: &'a RetroClick, p: ThemePalette, tr: &'static I18n) -> Element<'a, Message> {
    let list: Element<'a, Message> = if state.saved_sequences.is_empty() {
        label(p, tr.saved_seqs_empty, 14.5, p.text_muted).into()
    } else {
        column(state.saved_sequences.iter().enumerate().map(|(i, seq)| {
            let armed = state.pending_delete_index == Some(i);
            let title = format!("{}  —  {} {}", seq.name, seq.actions.len(), tr.actions_count_suffix);
            let delete = if armed { tr.btn_delete_armed } else { tr.btn_delete };
            row![
                accent_button(p, title, Message::SelectSavedSequence(i)).width(Fill),
                red_button(p, delete, armed, Message::ClickDeleteSavedSequence(i)),
            ]
            .spacing(8)
            .align_y(Alignment::Center)
            .into()
        }))
        .spacing(6)
        .into()
    };

    column![
        section_heading(p, "≡", tr.saved_seqs_title, 25.0),
        label(p, tr.saved_seqs_hint, 13.5, p.text_muted),
        list,
        accent_button(p, tr.btn_back_editor, Message::CloseLoadPicker),
    ]
    .spacing(10)
    .padding(6)
    .width(Fill)
    .into()
}

fn save_dialog_view<'a>(state: &'a RetroClick, p: ThemePalette, tr: &'static I18n) -> Element<'a, Message> {
    let mut body = column![
        section_heading(p, "💾", tr.save_dialog_title, 25.0),
        row![
            accent_button(p, tr.save_as_new_btn, Message::SelectSaveMode(SaveTargetMode::New)),
            accent_button(p, tr.save_overwrite_btn, Message::SelectSaveMode(SaveTargetMode::Overwrite)),
        ]
        .spacing(8),
    ]
    .spacing(10);

    body = match state.save_mode {
        SaveTargetMode::New => body.push(
            column![
                label(p, tr.new_seq_name_label, 13.5, p.text_heading),
                themed_input(
                    p,
                    tr.new_seq_name_placeholder,
                    &state.draft_sequence_name,
                    true,
                    Message::SetDraftSequenceName
                )
                .width(Fill),
            ]
            .spacing(4),
        ),
        SaveTargetMode::Overwrite => {
            let mut existing = column![section_heading(p, "❐", tr.choose_overwrite_title, 15.5)].spacing(6);
            if state.saved_sequences.is_empty() {
                existing = existing.push(label(p, tr.no_existing_to_overwrite, 13.5, p.text_muted));
            } else {
                for (i, seq) in state.saved_sequences.iter().enumerate() {
                    let marker = if state.overwrite_index == Some(i) { tr.selected_badge } else { "" };
                    existing = existing.push(
                        row![
                            accent_button(p, format!("{marker}{}", seq.name), Message::SelectOverwriteIndex(i)),
                            action_count(p, seq.actions.len(), tr.actions_count_suffix),
                        ]
                        .spacing(8)
                        .align_y(Alignment::Center),
                    );
                }
                existing = existing.push(
                    checkbox(state.confirm_overwrite)
                        .label(tr.confirm_overwrite_checkbox)
                        .on_toggle(|_| Message::ToggleConfirmOverwrite),
                );
            }
            body.push(existing)
        }
    };

    body.push(
        row![
            accent_button(p, tr.confirm_save_btn, Message::ConfirmSaveSequence),
            accent_button(p, tr.cancel_btn, Message::CancelSaveDialog),
        ]
        .spacing(8),
    )
    .padding(6)
    .width(Fill)
    .into()
}

fn sequence_editor<'a>(state: &'a RetroClick, p: ThemePalette, tr: &'static I18n) -> Element<'a, Message> {
    if state.show_load_picker {
        return load_picker_view(state, p, tr);
    }
    if state.show_save_dialog {
        return save_dialog_view(state, p, tr);
    }

    let current = if state.sequence_name.trim().is_empty() {
        tr.active_seq_none.to_string()
    } else {
        format!("{} {}", tr.active_seq_prefix, state.sequence_name)
    };

    let record_label = if state.recording.is_some() {
        let n = crate::platform::recorded_count();
        format!("■ {} · {n} ({})", tr.rec_now, state.record_hotkey_display())
    } else {
        format!("{} ({})", tr.btn_record, state.record_hotkey_display())
    };

    let mut actions = column![label(p, tr.seq_pick_hint, 12.5, p.text_muted)].spacing(8);
    for (i, action) in state.actions.iter().enumerate() {
        let cursor_label = match state.capture_countdown_for(i) {
            Some((sec, cur, total)) if total > 1 => format!("⏳ {sec} ({cur}/{total})"),
            Some((sec, _, _)) => format!("⏳ {sec}..."),
            None => tr.btn_cursor.to_string(),
        };
        let kind_name = match (action.kind, action.right_button) {
            (StepKind::Click, false) => tr.btn_left,
            (StepKind::Click, true) => tr.btn_right,
            (StepKind::Key, _) => tr.btn_key,
            (StepKind::Record, _) => tr.btn_record,
        };
        let target = target_label_for_handle(&state.windows, action.target_handle, tr);

        // The middle columns depend on the step kind: X/Y for clicks, the key for key
        // presses, and a summary for recordings. Fixed widths keep the columns lined up.
        const MID_W: f32 = 138.0;
        const POS_W: f32 = 118.0;
        let (mid, pos): (Element<'a, Message>, Element<'a, Message>) = match action.kind {
            StepKind::Click => (
                row![
                    field(
                        p,
                        tr.col_x,
                        themed_input(p, tr.col_x, &action.x, true, move |v| Message::UpdateX(i, v)).width(66.0)
                    ),
                    field(
                        p,
                        tr.col_y,
                        themed_input(p, tr.col_y, &action.y, true, move |v| Message::UpdateY(i, v)).width(66.0)
                    ),
                ]
                .spacing(6)
                .into(),
                field(p, tr.col_pos, accent_button(p, cursor_label, Message::PickCursorPosition(i)).width(POS_W)),
            ),
            StepKind::Key => {
                let key_label = if state.capturing_key == Some(KeyCapture::StepKey(i)) {
                    tr.hotkey_listening_btn.to_string()
                } else if action.key.is_empty() {
                    tr.key_none.to_string()
                } else {
                    format!("⌨ {}", action.key)
                };
                (
                    field(p, tr.btn_key, accent_button(p, key_label, Message::CaptureStepKey(i)).width(MID_W)),
                    Space::new().width(POS_W).into(),
                )
            }
            StepKind::Record => {
                let summary = if action.recording.is_empty() {
                    "—".to_string()
                } else {
                    format!("{} {} · {:.1}s", action.recording.len(), tr.rec_events_suffix, action.recording_secs())
                };
                let recording_here = state.recording.is_some_and(|r| r.step == Some(i));
                let (arm_label, arm_msg) = if recording_here {
                    (tr.rec_now, Message::ToggleRecording)
                } else if state.record_step == Some(i) {
                    (tr.rec_armed, Message::ToggleRecording)
                } else {
                    (tr.rec_arm_btn, Message::ArmRecord(i))
                };
                (
                    field(
                        p,
                        tr.btn_record,
                        container(label(p, summary, 13.0, p.text_primary)).width(MID_W).padding([7.0, 0.0]),
                    ),
                    field(p, tr.col_pos, accent_button(p, arm_label, arm_msg).width(POS_W)),
                )
            }
        };

        // A recorded step can't become a click/key (and vice versa), and replays with its own
        // timing, so it shows a fixed kind and no delay box.
        let (kind_col, delay_col): (Element<'_, Message>, Element<'_, Message>) = if action.kind == StepKind::Record {
            (
                field(
                    p,
                    tr.col_button,
                    accent_button(p, kind_name, Message::CycleStepKind(i))
                        .on_press_maybe(None)
                        .padding([7.5, 4.0])
                        .width(84.0),
                ),
                Space::new().width(84.0).into(),
            )
        } else {
            (
                field(p, tr.col_button, accent_button(p, kind_name, Message::CycleStepKind(i)).width(84.0)),
                field(
                    p,
                    tr.col_delay,
                    themed_input(p, "ms", &action.delay_ms, true, move |v| Message::UpdateDelay(i, v)).width(84.0),
                ),
            )
        };

        actions = actions.push(
            row![
                column![
                    label(p, "#", 11.5, p.text_muted),
                    label(p, (i + 1).to_string(), 13.5, p.text_primary).width(24.0),
                ]
                .spacing(2),
                field(p, tr.col_target, accent_button(p, target, Message::CycleActionTarget(i))),
                mid,
                kind_col,
                delay_col,
                pos,
                field(
                    p,
                    tr.col_order,
                    row![accent_button(p, "↑", Message::MoveUp(i)), accent_button(p, "↓", Message::MoveDown(i))]
                        .spacing(3),
                ),
                field(p, tr.col_del, red_button(p, "✕", false, Message::DeleteAction(i)).padding([7.5, 10.5])),
            ]
            .spacing(6)
            .align_y(Alignment::End),
        );
    }

    column![
        section_heading(p, "≡", tr.seq_editor_title, 25.0),
        label(p, current, 14.5, p.text_heading),
        row![
            accent_button(p, tr.add_click_btn, Message::AddClick),
            accent_button(p, record_label, Message::ToggleRecording),
        ]
        .spacing(8),
        row![
            accent_button(p, tr.new_seq_btn, Message::NewSequence),
            accent_button(p, tr.save_seq_btn, Message::OpenSaveDialog),
            accent_button(p, tr.load_seq_btn, Message::OpenLoadPicker),
        ]
        .spacing(8),
        actions,
    ]
    .spacing(11)
    .padding(6)
    .width(Fill)
    .into()
}

// ------------------------------------------------------------------ windows

fn window_manager<'a>(state: &'a RetroClick, p: ThemePalette, tr: &'static I18n) -> Element<'a, Message> {
    let list: Element<'a, Message> = if state.windows.is_empty() {
        label(p, tr.no_windows_listed, 13.5, p.text_muted).into()
    } else {
        column(state.windows.iter().map(|w| window_row(w, state.selected_windows.contains(&w.handle), p, tr)))
            .spacing(6)
            .into()
    };

    column![
        section_heading(p, "❐", tr.win_mgr_title, 25.0),
        row![
            accent_button(p, format!("↻ {}", tr.refresh_btn), Message::RefreshWindows),
            accent_button(p, tr.clear_btn, Message::ClearTargets),
            label(p, format!("{} {}", state.selected_windows.len(), tr.selected_suffix), 13.5, p.text_heading),
        ]
        .spacing(8)
        .align_y(Alignment::Center),
        list,
    ]
    .spacing(11)
    .padding(6)
    .width(Fill)
    .into()
}

fn window_row<'a>(window: &'a WindowInfo, selected: bool, p: ThemePalette, tr: &I18n) -> Element<'a, Message> {
    let mut state_label = match &window.blocked_reason {
        Some(reason) => format!("{} {reason}", tr.win_blocked_prefix),
        None if selected => tr.win_selected.to_string(),
        None => tr.win_available.to_string(),
    };
    if window.minimized {
        state_label.push_str(" [▁]");
    }
    let text_label = format!(
        "{state_label} | {} | {} {} | {}",
        window.title, tr.win_pid_label, window.process_id, window.process_name
    );

    if window.blocked_reason.is_some() {
        let content = container(label(p, text_label, 12.5, p.text_muted)).padding(6);
        return styled_container(p, p.panel_bg, p.border_color, 1.0, content);
    }
    accent_button(p, text_label, Message::ToggleTarget(window.handle)).width(Fill).into()
}

// ------------------------------------------------------------------ themes

fn theme_gallery<'a>(state: &'a RetroClick, p: ThemePalette, tr: &'static I18n) -> Element<'a, Message> {
    let (tip, caption) = tip_for(state.mascot_seed, tr);
    let theme_row = |themes: &[ThemeChoice]| {
        row(themes.iter().map(|&t| {
            // Each button shows that theme's own mark (glyph or picture) next to its name.
            let content = row![
                brand_mark(PALETTES[t as usize], 18.0, 14.5, p.accent_text),
                label(p, theme_name(t, tr), 14.5, p.accent_text)
            ]
            .spacing(6)
            .align_y(Alignment::Center);
            button(content)
                .on_press(Message::SetTheme(t))
                .padding([7.5, 13.0])
                .style(move |_: &Theme, status| button::Style {
                    background: Some(Background::Color(if hovered(status) {
                        Color { a: 0.88, ..p.accent }
                    } else {
                        p.accent
                    })),
                    text_color: p.accent_text,
                    border: border(p.border_color, p.border_width, p.radius),
                    shadow: bevel_shadow(p, status),
                    ..Default::default()
                })
                .into()
        }))
        .spacing(8)
    };

    column![
        section_heading(p, "◈", tr.themes_title, 25.0),
        label(
            p,
            format!(
                "{} {} {}",
                tr.active_theme_prefix,
                theme_name(state.selected_theme, tr),
                tr.active_theme_saved_suffix
            ),
            14.5,
            p.text_heading,
        ),
        styled_container(
            p,
            p.panel_bg,
            p.accent,
            p.border_width,
            column![label(p, tip, 14.5, p.text_primary), label(p, caption, 11.5, p.text_muted)]
                .spacing(4)
                .align_x(Alignment::Center)
                .padding(12),
        ),
        theme_row(&ThemeChoice::ALL[..4]),
        theme_row(&ThemeChoice::ALL[4..]),
    ]
    .spacing(11)
    .padding(6)
    .width(Fill)
    .into()
}