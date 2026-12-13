#![windows_subsystem = "windows"]
mod app;
mod i18n;
mod platform;
mod ui;

use app::{Message, RetroClick};
use iced::keyboard::{self, Key};
use iced::window;
use iced::{Size, Subscription, Theme};
use std::time::Duration;

fn main() -> iced::Result {
    // A second launch only brings the running window forward, then quits.
    if platform::activate_existing_instance() {
        return Ok(());
    }
    // If anything ever crashes, still let go of held keys and remove the tray icon.
    let default_hook = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        platform::cleanup_before_exit();
        default_hook(info);
    }));
    iced::application(RetroClick::default, app::update_with_tasks, ui::main_window::view)
        .title("RetroClicker")
        // Pixel font for the Default theme's titles (see ui::main_window::PIXEL_FONT).
        .font(include_bytes!("../assets/VT323-Regular.ttf").as_slice())
        .window(window::Settings {
            size: Size::new(app::WINDOW_SIZE.0, app::WINDOW_SIZE.1),
            resizable: false,
            // The app draws its own title bar (see ui::main_window::title_bar).
            decorations: false,
            icon: window::icon::from_rgba(include_bytes!("../assets/icon_64.rgba").to_vec(), 64, 64).ok(),
            // The X button is handled by the app (tray or exit), not by iced.
            exit_on_close_request: false,
            ..Default::default()
        })
        .theme(|_: &RetroClick| Theme::Dark)
        .subscription(subscription)
        .run()
}

/// Text name of a pressed key ("F9", "A", "Space", ...). Modifier-only keys are ignored.
fn key_label(key: &Key) -> Option<String> {
    let label = match key {
        Key::Named(named) => format!("{named:?}"),
        Key::Character(c) => c.to_uppercase(),
        Key::Unidentified => return None,
    };
    const MODIFIERS: [&str; 10] =
        ["Shift", "Control", "Alt", "AltGraph", "Super", "Meta", "Hyper", "CapsLock", "Fn", "FnLock"];
    (!MODIFIERS.contains(&label.as_str())).then_some(label)
}

fn subscription(state: &RetroClick) -> Subscription<Message> {
    // The UI wakes up 10x/s while clicking or capturing, 5x/s otherwise.
    // Each wake-up rebuilds the view, so a slower idle tick saves CPU.
    // (The start/stop hotkey itself is global and handled in platform.rs.)
    // Hidden in the tray and idle, nothing is drawn, so it only needs to watch the hotkeys.
    let tick_ms = if state.is_busy() {
        100
    } else if platform::is_minimized_to_tray() {
        400
    } else {
        200
    };
    let tick = iced::time::every(Duration::from_millis(tick_ms)).map(|_| Message::PollEngine);
    let close = window::close_requests().map(|_| Message::HandleWindowCloseRequested);

    let mut subs = vec![tick, close];

    // Key presses are only needed while Settings is capturing a new hotkey.
    if state.capturing_key.is_some() {
        subs.push(keyboard::listen().filter_map(|event| match event {
            keyboard::Event::KeyPressed { key, .. } => key_label(&key).map(Message::CapturedHotkey),
            _ => None,
        }));
    }

    Subscription::batch(subs)
}