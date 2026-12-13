use crate::i18n::{self, f, msg};
use crate::platform::{self, Hotkey, InputEvent, MouseButton, RecordedEvent, WindowInfo};
use serde::{Deserialize, Serialize};
use std::collections::HashSet;
use std::fs;
use std::path::PathBuf;
use std::sync::{
    Arc, Mutex, OnceLock,
    atomic::{AtomicBool, AtomicUsize, Ordering::Relaxed},
};
use std::thread;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

const MULTI_SEQUENCES_FILE: &str = "retroclick-sequences.json";
const LEGACY_SEQUENCE_FILE: &str = "retroclick-sequence.json";
const EXPORT_SEQUENCES_FILE: &str = "retroclick-sequences-export.json";
const SETTINGS_FILE: &str = "retroclick-settings.json";
const DHIKR_COUNT: usize = 15;
pub const DEFAULT_HOTKEY: &str = "F9";
pub const DEFAULT_RECORD_HOTKEY: &str = "F8";
/// Number of tips shown under the dashboard and on the Themes page.
pub const TIP_COUNT: usize = 10;
/// Size of the tutorial box (width, maximum height); it is shown in the middle of the window.
pub const TUTORIAL_SIZE: (f32, f32) = (600.0, 560.0);
/// Shown in the title bar, one at random per launch (English in every language).
pub const TITLE_QUIPS: [&str; 10] = [
    "Must... click... them... all...",
    "Your mouse called. It wants a vacation.",
    "One does not simply stop clicking.",
    "I have clicked things you people wouldn't believe.",
    "Click. Repeat. Ascend.",
    "I don't sleep. I click.",
    "Today's forecast: 100% chance of clicks.",
    "Hello darkness, my old cursor.",
    "Keep calm and let me click.",
    "Every click you make, I'll be watching you.",
];

pub const WINDOW_SIZE: (f32, f32) = (1070.0, 750.0);
/// The engine checks for stop / deadline / screen change at least this often.
/// Shortest delay a click or key step may have.
const MIN_DELAY_MS: u64 = 1;
const ENGINE_SLICE: Duration = Duration::from_millis(25);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum ThemeChoice {
    #[default]
    // Settings saved with the removed Steam theme open with the default one.
    #[serde(alias = "SteamClassic")]
    Win10Modern,
    #[serde(alias = "Windows98")]
    Windows95,
    Futuristic,
    Sakura,
    PacMan,
    HatsuneMiku,
    Vaporwave,
    /// Green-on-black CRT look with scanlines (was named Hacker).
    #[serde(alias = "Hacker")]
    Terminal,
}

impl ThemeChoice {
    pub const ALL: [ThemeChoice; 8] = [
        Self::Win10Modern,
        Self::Windows95,
        Self::Futuristic,
        Self::Sakura,
        Self::PacMan,
        Self::HatsuneMiku,
        Self::Vaporwave,
        Self::Terminal,
    ];
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum AppLanguage {
    // Bengali was removed; settings saved with it open in English.
    #[default]
    #[serde(alias = "Bengali")]
    English,
    Mandarin,
    Hindi,
    Spanish,
    Arabic,
    French,
    Portuguese,
    Russian,
    Japanese,
    Korean,
    German,
    Indonesian,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Page {
    #[default]
    Dashboard,
    Sequences,
    Windows,
    Themes,
    Settings,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum RunMode {
    #[default]
    Sequential,
    IndependentTimers,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum LimitMode {
    #[default]
    Time,
    Repeats,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SaveTargetMode {
    New,
    Overwrite,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StatusTone {
    Standby,
    Running,
    Alert,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct PersistedSettings {
    #[serde(default)]
    theme: ThemeChoice,
    #[serde(default)]
    language: AppLanguage,
    #[serde(default)]
    minimize_to_tray_on_close: bool,
    /// False until the user answers the "minimize or exit?" question on first close.
    #[serde(default)]
    close_choice_made: bool,
    /// False until the welcome note shown on the first launch was closed.
    #[serde(default)]
    welcome_seen: bool,
    #[serde(default)]
    hotkey_label: Option<String>,
    #[serde(default)]
    record_hotkey_label: Option<String>,
}

/// What a step does when it runs.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum StepKind {
    /// Left or right click at X/Y (see `right_button`).
    #[default]
    Click,
    /// Press and release one key.
    Key,
    /// Play back a recorded set of mouse clicks and key presses.
    Record,
}

/// Which key the Settings / step editor is waiting for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KeyCapture {
    StartHotkey,
    RecordHotkey,
    StepKey(usize),
}

/// A recording in progress.
#[derive(Debug, Clone, Copy)]
pub struct ActiveRecording {
    /// Step that receives the result (`None` = a new step is added).
    pub step: Option<usize>,
    target: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ClickAction {
    pub x: String,
    pub y: String,
    pub right_button: bool,
    pub delay_ms: String,
    #[serde(default)]
    pub target_handle: Option<usize>,
    #[serde(default)]
    pub kind: StepKind,
    /// Key label for `StepKind::Key` ("A", "Enter", "F5", ...).
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub key: String,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub recording: Vec<RecordedEvent>,
    /// Recording length in ms, up to the moment it was stopped (Record steps have no delay).
    #[serde(default, skip_serializing_if = "is_zero")]
    pub recording_ms: u32,
}

fn is_zero(v: &u32) -> bool {
    *v == 0
}

impl ClickAction {
    fn new(kind: StepKind, target_handle: Option<usize>) -> Self {
        Self {
            x: "0".into(),
            y: "0".into(),
            right_button: false,
            delay_ms: "500".into(),
            target_handle,
            kind,
            key: String::new(),
            recording: Vec::new(),
            recording_ms: 0,
        }
    }

    /// Length of the recording in seconds.
    pub fn recording_secs(&self) -> f32 {
        self.recording_ms.max(self.recording.last().map_or(0, |e| e.at_ms)) as f32 / 1000.0
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SavedSequence {
    pub name: String,
    pub actions: Vec<ClickAction>,
}

struct PendingCursorCapture {
    action_index: usize,
    queue: Vec<usize>,
    current_pos: usize,
    ready_at: Instant,
}

pub struct RetroClick {
    pub status: String,
    tone: StatusTone,
    pub page: Page,
    pub sequence_name: String,
    pub actions: Vec<ClickAction>,
    pub saved_sequences: Vec<SavedSequence>,
    pub pending_delete_index: Option<usize>,
    pub show_load_picker: bool,
    pub show_save_dialog: bool,
    pub save_mode: SaveTargetMode,
    pub draft_sequence_name: String,
    pub overwrite_index: Option<usize>,
    pub confirm_overwrite: bool,
    pub selected_theme: ThemeChoice,
    pub language: AppLanguage,
    pub hotkey_label: String,
    pub record_hotkey_label: String,
    pub capturing_key: Option<KeyCapture>,
    /// Step that the next recording goes into (`None` = add a new step).
    pub record_step: Option<usize>,
    pub recording: Option<ActiveRecording>,
    pub minimize_to_tray_on_close: bool,
    pub close_choice_made: bool,
    /// The first-close question (minimize to tray or exit) is showing.
    pub show_close_prompt: bool,
    pub show_import_overwrite_warning: bool,
    pending_import_path: Option<String>,
    pub mascot_seed: u8,
    pub show_tutorial: bool,
    /// The welcome note of the first launch is showing.
    pub show_welcome: bool,
    pub dhikr_index: usize,
    /// Funny title-bar line, picked once per launch.
    pub quip_index: usize,
    pub dhikr_blink_on: bool,
    last_dhikr_swap: Instant,
    last_blink_toggle: Instant,
    pub windows: Vec<WindowInfo>,
    pub selected_windows: HashSet<usize>,
    pub run_mode: RunMode,
    pub limit_mode: LimitMode,
    pub duration_minutes: String,
    pub repeat_count: String,
    pub is_running: bool,
    is_unlimited_run: bool,
    run_deadline: Option<Instant>,
    run_length: Option<Duration>,
    run_total_repeats: Option<usize>,
    pending_capture: Option<PendingCursorCapture>,
    engine: Option<Arc<EngineControl>>,
}

struct EngineControl {
    cancel: AtomicBool,
    active: AtomicBool,
    cycles_done: AtomicUsize,
    outcome: Mutex<Option<String>>,
}

/// One input to send, then how long to wait before the next one.
#[derive(Clone, Copy)]
struct ParsedAction {
    event: InputEvent,
    delay_ms: u64,
    target_handle: Option<usize>,
}

/// Everything the engine thread needs for one run.
struct RunPlan {
    targets: Vec<usize>,
    actions: Vec<ParsedAction>,
    mode: RunMode,
    max_repeats: Option<usize>,
    deadline: Option<Instant>,
    screen: (i32, i32),
}

#[derive(Debug, Clone)]
pub enum Message {
    Nav(Page),
    ToggleTutorial,
    CloseWelcome,

    ChooseSequence,
    NewSequence,
    AddClick,
    UpdateX(usize, String),
    UpdateY(usize, String),
    UpdateDelay(usize, String),
    CycleStepKind(usize),
    CaptureStepKey(usize),
    ArmRecord(usize),
    ToggleRecording,
    CycleActionTarget(usize),
    MoveUp(usize),
    MoveDown(usize),
    DeleteAction(usize),

    OpenLoadPicker,
    CloseLoadPicker,
    SelectSavedSequence(usize),
    ClickDeleteSavedSequence(usize),

    OpenSaveDialog,
    CancelSaveDialog,
    SelectSaveMode(SaveTargetMode),
    SetDraftSequenceName(String),
    SelectOverwriteIndex(usize),
    ToggleConfirmOverwrite,
    ConfirmSaveSequence,

    RefreshWindows,
    ToggleTarget(usize),
    ClearTargets,
    PickCursorPosition(usize),

    SetTheme(ThemeChoice),
    SetLanguage(AppLanguage),
    BeginEditHotkey(KeyCapture),
    CapturedHotkey(String),
    ResetDefaultHotkey(Hotkey),
    ToggleMinimizeToTrayOnClose,
    HandleWindowCloseRequested,
    /// Answer to the first-close question: true = minimize to tray, false = exit.
    ChooseCloseAction(bool),
    DismissClosePrompt,
    /// In-app title bar: drag the window, minimize to the taskbar or to the tray.
    DragWindow,
    MinimizeToTaskbar,
    MinimizeToTray,
    ExportSequences,
    RequestImportSequences,
    ConfirmImportAndReplaceSequences,
    CancelImportSequences,

    SetRunMode(RunMode),
    SelectLimitMode(LimitMode),
    SetDurationMinutes(String),
    SetRepeatCount(String),
    StartClicking,
    StopClicking,
    PollEngine,
}

impl RetroClick {
    /// The start/stop hotkey as shown to the user. Ctrl is fixed; only the key is editable.
    pub fn hotkey_display(&self) -> String {
        format!("Ctrl+{}", self.hotkey_label)
    }

    pub fn record_hotkey_display(&self) -> String {
        format!("Ctrl+{}", self.record_hotkey_label)
    }

    pub fn status_tone(&self) -> StatusTone {
        if self.is_running || self.recording.is_some() { StatusTone::Running } else { self.tone }
    }

    /// True while the UI needs its fast tick (a run, a recording or a capture countdown).
    pub fn is_busy(&self) -> bool {
        self.is_running || self.recording.is_some() || self.pending_capture.is_some()
    }

    fn info(&mut self, msg: impl Into<String>) {
        self.status = msg.into();
        self.tone = StatusTone::Standby;
    }

    fn alert(&mut self, msg: impl Into<String>) {
        self.status = msg.into();
        self.tone = StatusTone::Alert;
    }

    fn report(&mut self, result: Result<(), String>, ok: impl Into<String>) {
        match result {
            Ok(()) => self.info(ok),
            Err(err) => self.alert(err),
        }
    }

    fn cycles_done(&self) -> usize {
        self.engine.as_ref().map_or(0, |e| e.cycles_done.load(Relaxed))
    }

    fn time_left(&self) -> Option<Duration> {
        self.run_deadline.map(|d| d.saturating_duration_since(Instant::now()))
    }

    pub fn countdown_text(&self) -> String {
        if !self.is_running {
            return "--:--".into();
        }
        if let Some(total) = self.run_total_repeats {
            return format!("×{}", total.saturating_sub(self.cycles_done()));
        }
        if self.is_unlimited_run {
            return i18n::t(self.language).unlimited_countdown.into();
        }
        match self.time_left() {
            Some(rem) => format!("{:02}:{:02}", rem.as_secs() / 60, rem.as_secs() % 60),
            None => "--:--".into(),
        }
    }

    /// True when 20% (or less) of the run is left, for both time and repeat limits.
    pub fn countdown_is_critical(&self) -> bool {
        if !self.is_running || self.is_unlimited_run {
            return false;
        }
        if let Some(total) = self.run_total_repeats {
            let remaining = total.saturating_sub(self.cycles_done());
            return total >= 2 && remaining > 0 && remaining <= total.div_ceil(5);
        }
        match (self.time_left(), self.run_length) {
            (Some(rem), Some(len)) => !rem.is_zero() && rem.as_secs_f64() <= len.as_secs_f64() * 0.2,
            _ => false,
        }
    }

    /// (seconds left, current target number, total targets) while capturing for `index`.
    pub fn capture_countdown_for(&self, index: usize) -> Option<(u64, usize, usize)> {
        let p = self.pending_capture.as_ref().filter(|p| p.action_index == index)?;
        let rem = p.ready_at.saturating_duration_since(Instant::now());
        (!rem.is_zero()).then(|| {
            let secs = rem.as_secs_f32().ceil().clamp(1.0, 3.0) as u64;
            (secs, p.current_pos + 1, p.queue.len())
        })
    }
}

/// Cheap time-based pseudo random number in 0..n (no extra crate needed).
fn rand_below(n: usize, salt: u64) -> usize {
    let d = SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default();
    ((d.subsec_nanos() as u64 ^ d.as_secs().wrapping_mul(salt)) % n as u64) as usize
}

/// Random index in 0..n that differs from `avoid`.
fn rand_other(n: usize, salt: u64, avoid: Option<usize>) -> usize {
    let i = rand_below(n, salt);
    if Some(i) == avoid { (i + 1) % n } else { i }
}

fn next_mascot_seed(avoid: Option<u8>) -> u8 {
    rand_other(TIP_COUNT, 1_103_515_245, avoid.map(usize::from)) as u8
}

/// Data files live in %APPDATA%\RetroClicker (or the current folder if that fails),
/// so nothing is lost when the app is started from another folder or a shortcut.
fn data_path(name: &str) -> PathBuf {
    static DIR: OnceLock<Option<PathBuf>> = OnceLock::new();
    let dir = DIR.get_or_init(|| {
        let dir = PathBuf::from(std::env::var_os("APPDATA")?).join("RetroClicker");
        fs::create_dir_all(&dir).ok().map(|_| dir)
    });
    dir.as_ref().map_or_else(|| PathBuf::from(name), |d| d.join(name))
}

/// Reads a data file, falling back to the old location (current folder) once.
fn read_data(name: &str) -> Option<String> {
    fs::read_to_string(data_path(name)).or_else(|_| fs::read_to_string(name)).ok()
}

fn file_error(e: impl std::fmt::Display) -> String {
    f(msg().file_error, &[&e])
}

/// Writes to a temporary file first and then swaps it in, so a crash or power cut
/// mid-write can never leave a half-written (and then unreadable) file behind.
fn write_json<T: Serialize + ?Sized>(path: PathBuf, value: &T) -> Result<(), String> {
    let json = serde_json::to_string_pretty(value).map_err(file_error)?;
    let tmp = path.with_extension("json.tmp");
    fs::write(&tmp, json).and_then(|()| fs::rename(&tmp, &path)).map_err(file_error)
}

/// Makes loaded or imported sequences safe to use, even if the file was edited by hand:
/// recordings in time order and within the size limit, and their length consistent.
fn sanitize_sequences(mut list: Vec<SavedSequence>) -> Vec<SavedSequence> {
    for a in list.iter_mut().flat_map(|s| s.actions.iter_mut()) {
        a.recording.truncate(platform::MAX_RECORDED_EVENTS);
        a.recording.sort_by_key(|e| e.at_ms);
        let last = a.recording.last().map_or(0, |e| e.at_ms);
        a.recording_ms = a.recording_ms.max(last);
        if a.kind != StepKind::Record {
            a.recording = Vec::new();
            a.recording_ms = 0;
        }
    }
    list
}

/// Import files bigger than this are refused instead of being read into memory.
const MAX_IMPORT_BYTES: u64 = 50 * 1024 * 1024;

fn load_saved_sequences_from_disk() -> Vec<SavedSequence> {
    if let Some(list) = read_data(MULTI_SEQUENCES_FILE).and_then(|s| serde_json::from_str(&s).ok()) {
        return sanitize_sequences(list);
    }
    read_data(LEGACY_SEQUENCE_FILE)
        .and_then(|s| serde_json::from_str::<SavedSequence>(&s).ok())
        .map_or_else(Vec::new, |single| sanitize_sequences(vec![single]))
}

fn persist_saved_sequences_to_disk(list: &[SavedSequence]) -> Result<(), String> {
    write_json(data_path(MULTI_SEQUENCES_FILE), list)
}

fn load_settings_from_disk() -> PersistedSettings {
    let contents = read_data(SETTINGS_FILE).unwrap_or_default();
    let defaults = |theme| PersistedSettings {
        theme,
        language: AppLanguage::default(),
        minimize_to_tray_on_close: false,
        close_choice_made: false,
        welcome_seen: false,
        hotkey_label: None,
        record_hotkey_label: None,
    };
    let mut settings = serde_json::from_str::<PersistedSettings>(&contents)
        .ok()
        // Very old settings files only stored the theme.
        .or_else(|| serde_json::from_str::<ThemeChoice>(&contents).ok().map(defaults))
        .unwrap_or_else(|| defaults(ThemeChoice::ALL[rand_below(ThemeChoice::ALL.len(), 11_400_714_819_323_198_485)]));
    // A missing, unusable or duplicate hotkey (e.g. a hand-edited file) goes back to the default.
    let usable = |h: &Option<String>| h.as_deref().is_some_and(platform::is_supported_hotkey);
    if !usable(&settings.hotkey_label) {
        settings.hotkey_label = Some(DEFAULT_HOTKEY.into());
    }
    let same = settings.record_hotkey_label.as_deref().zip(settings.hotkey_label.as_deref());
    if !usable(&settings.record_hotkey_label) || same.is_some_and(|(r, s)| r.eq_ignore_ascii_case(s)) {
        settings.record_hotkey_label = Some(DEFAULT_RECORD_HOTKEY.into());
    }
    if settings.record_hotkey_label == settings.hotkey_label {
        settings.hotkey_label = Some(DEFAULT_HOTKEY.into());
        settings.record_hotkey_label = Some(DEFAULT_RECORD_HOTKEY.into());
    }
    settings
}

fn persist_settings_to_disk(state: &RetroClick) -> Result<(), String> {
    let payload = PersistedSettings {
        theme: state.selected_theme,
        language: state.language,
        minimize_to_tray_on_close: state.minimize_to_tray_on_close,
        close_choice_made: state.close_choice_made,
        welcome_seen: !state.show_welcome,
        hotkey_label: Some(state.hotkey_label.clone()),
        record_hotkey_label: Some(state.record_hotkey_label.clone()),
    };
    write_json(data_path(SETTINGS_FILE), &payload)
}

fn apply_imported_sequences_from_path(state: &mut RetroClick, source_path: &str) {
    state.show_import_overwrite_warning = false;
    state.pending_import_path = None;

    let imported = fs::metadata(source_path)
        .map_err(file_error)
        .and_then(
            |m| if m.len() > MAX_IMPORT_BYTES { Err(file_error("file is too large (over 50 MB)")) } else { Ok(()) },
        )
        .and_then(|()| fs::read_to_string(source_path).map_err(file_error))
        .and_then(|s| serde_json::from_str::<Vec<SavedSequence>>(&s).map_err(file_error))
        .map(sanitize_sequences)
        .and_then(|list| persist_saved_sequences_to_disk(&list).map(|()| list));

    match imported {
        Ok(list) => {
            let n = list.len();
            state.saved_sequences = list;
            state.pending_delete_index = None;
            state.sequence_name.clear();
            state.actions.clear();
            remap_steps(state, |_| None);
            state.info(f(msg().imported_replaced, &[&n]));
        }
        Err(err) => state.alert(err),
    }
}

impl Default for RetroClick {
    fn default() -> Self {
        let settings = load_settings_from_disk();
        let now = Instant::now();
        let hotkey = settings.hotkey_label.unwrap_or_else(|| DEFAULT_HOTKEY.into());
        let record_hotkey = settings.record_hotkey_label.unwrap_or_else(|| DEFAULT_RECORD_HOTKEY.into());
        let tr = i18n::t(settings.language);
        i18n::set_current(settings.language);

        platform::set_tray_minimize_enabled(settings.minimize_to_tray_on_close);
        // Windows must not slow the clicker down while it is in the background or the tray.
        platform::keep_self_unthrottled();
        platform::set_global_hotkey(Hotkey::StartStop, &hotkey);
        platform::set_global_hotkey(Hotkey::Record, &record_hotkey);

        Self {
            status: format!("{}Ctrl+{hotkey}{}", tr.status_ready_prefix, tr.status_ready_suffix),
            tone: StatusTone::Standby,
            page: Page::Dashboard,
            sequence_name: String::new(),
            actions: Vec::new(),
            saved_sequences: load_saved_sequences_from_disk(),
            pending_delete_index: None,
            show_load_picker: false,
            show_save_dialog: false,
            save_mode: SaveTargetMode::New,
            draft_sequence_name: String::new(),
            overwrite_index: None,
            confirm_overwrite: false,
            selected_theme: settings.theme,
            language: settings.language,
            hotkey_label: hotkey,
            record_hotkey_label: record_hotkey,
            capturing_key: None,
            record_step: None,
            recording: None,
            minimize_to_tray_on_close: settings.minimize_to_tray_on_close,
            close_choice_made: settings.close_choice_made,
            show_close_prompt: false,
            show_import_overwrite_warning: false,
            pending_import_path: None,
            mascot_seed: next_mascot_seed(None),
            show_tutorial: false,
            show_welcome: !settings.welcome_seen,
            dhikr_index: rand_below(DHIKR_COUNT, 6_364_136_223_846_793_005),
            quip_index: rand_below(TITLE_QUIPS.len(), 1_442_695_040_888_963_407),
            dhikr_blink_on: true,
            last_dhikr_swap: now,
            last_blink_toggle: now,
            windows: Vec::new(),
            selected_windows: HashSet::new(),
            run_mode: RunMode::Sequential,
            limit_mode: LimitMode::Time,
            duration_minutes: String::new(),
            repeat_count: String::new(),
            is_running: false,
            is_unlimited_run: false,
            run_deadline: None,
            run_length: None,
            run_total_repeats: None,
            pending_capture: None,
            engine: None,
        }
    }
}

/// Runs `update`, plus the window actions of the in-app title bar.
pub fn update_with_tasks(state: &mut RetroClick, message: Message) -> iced::Task<Message> {
    use iced::window;
    match message {
        Message::DragWindow => window::latest().and_then(window::drag),
        Message::MinimizeToTaskbar => window::latest().and_then(|id| window::minimize(id, true)),
        other => {
            update(state, other);
            iced::Task::none()
        }
    }
}

pub fn update(state: &mut RetroClick, message: Message) {
    let tr = i18n::t(state.language);

    match message {
        Message::Nav(page) => {
            state.pending_delete_index = None;
            state.show_import_overwrite_warning = false;
            state.show_load_picker = false;
            state.show_save_dialog = false;
            state.capturing_key = None;
            state.page = page;
            match page {
                Page::Dashboard => state.info(tr.status_dashboard_active),
                Page::Sequences => state.info(tr.status_seq_editor_active),
                Page::Windows => refresh_windows(state),
                Page::Themes => state.info(tr.status_themes_active),
                Page::Settings => state.info(tr.status_settings_active),
            }
        }

        Message::ToggleTutorial => state.show_tutorial = !state.show_tutorial,
        Message::CloseWelcome => {
            state.show_welcome = false;
            // Remembered, so the note only shows on the very first launch.
            if let Err(e) = persist_settings_to_disk(state) {
                state.alert(e);
            }
        }

        Message::ChooseSequence => {
            state.pending_delete_index = None;
            state.show_load_picker = false;
            state.show_save_dialog = false;
            state.page = Page::Sequences;
            state.info(tr.status_seq_opened);
        }
        Message::NewSequence => {
            state.sequence_name.clear();
            state.actions.clear();
            remap_steps(state, |_| None);
            state.pending_delete_index = None;
            state.show_load_picker = false;
            state.show_save_dialog = false;
            state.confirm_overwrite = false;
            state.page = Page::Sequences;
            state.info(tr.status_new_seq_started);
        }
        Message::AddClick => {
            state.actions.push(ClickAction::new(StepKind::Click, default_step_target(state)));
            state.info(tr.status_click_added);
        }
        Message::UpdateX(i, v) => edit_action(state, i, |a| a.x = v),
        Message::UpdateY(i, v) => edit_action(state, i, |a| a.y = v),
        Message::UpdateDelay(i, v) => edit_action(state, i, |a| a.delay_ms = v),
        Message::CycleStepKind(i) => {
            // Left -> Right -> Key -> Left. Recorded steps stay recordings (made only by Record).
            edit_action(state, i, |a| {
                (a.kind, a.right_button) = match (a.kind, a.right_button) {
                    (StepKind::Click, false) => (StepKind::Click, true),
                    (StepKind::Click, true) => (StepKind::Key, false),
                    (StepKind::Key, _) => (StepKind::Click, false),
                    (StepKind::Record, r) => (StepKind::Record, r),
                }
            });
        }
        Message::CaptureStepKey(i) => {
            state.capturing_key = Some(KeyCapture::StepKey(i));
            state.info(f(msg().press_step_key, &[&(i + 1)]));
        }
        Message::ArmRecord(i) => {
            state.record_step = Some(i);
            let text = f(msg().step_will_record, &[&(i + 1), &state.record_hotkey_display()]);
            state.info(text);
        }
        Message::ToggleRecording => toggle_recording(state),
        Message::CycleActionTarget(i) => {
            // Cycles: all selected windows -> each selected window -> back to all.
            let targets: Vec<Option<usize>> =
                std::iter::once(None).chain(state.selected_windows.iter().copied().map(Some)).collect();
            edit_action(state, i, |a| {
                let pos = targets.iter().position(|t| *t == a.target_handle).unwrap_or(0);
                a.target_handle = targets[(pos + 1) % targets.len()];
            });
        }
        Message::MoveUp(i) => {
            if i > 0 && i < state.actions.len() {
                state.actions.swap(i, i - 1);
                remap_steps(state, |r| {
                    Some(if r == i {
                        i - 1
                    } else if r == i - 1 {
                        i
                    } else {
                        r
                    })
                });
            }
        }
        Message::MoveDown(i) => {
            if i + 1 < state.actions.len() {
                state.actions.swap(i, i + 1);
                remap_steps(state, |r| {
                    Some(if r == i {
                        i + 1
                    } else if r == i + 1 {
                        i
                    } else {
                        r
                    })
                });
            }
        }
        Message::DeleteAction(i) => {
            if i < state.actions.len() {
                state.actions.remove(i);
                remap_steps(state, |r| (r != i).then(|| if r > i { r - 1 } else { r }));
                state.info(tr.status_click_deleted);
            }
        }

        Message::OpenLoadPicker => {
            state.saved_sequences = load_saved_sequences_from_disk();
            state.pending_delete_index = None;
            state.show_save_dialog = false;
            state.show_load_picker = true;
            let n = state.saved_sequences.len();
            state.info(f(msg().saved_available, &[&n]));
        }
        Message::CloseLoadPicker => {
            state.pending_delete_index = None;
            state.show_load_picker = false;
            state.page = Page::Sequences;
            state.info(tr.status_back_editor);
        }
        Message::SelectSavedSequence(i) => {
            let Some(item) = state.saved_sequences.get(i).cloned() else {
                return state.alert(msg().seq_not_found);
            };
            state.actions = item.actions;
            remap_steps(state, |_| None);
            state.pending_delete_index = None;
            state.show_load_picker = false;
            state.show_save_dialog = false;
            state.confirm_overwrite = false;
            state.page = Page::Sequences;
            state.info(f(msg().seq_loaded, &[&item.name]));
            state.sequence_name = item.name;
        }
        Message::ClickDeleteSavedSequence(i) => delete_saved_sequence(state, i),

        Message::OpenSaveDialog => {
            state.saved_sequences = load_saved_sequences_from_disk();
            state.pending_delete_index = None;
            state.show_load_picker = false;
            state.show_save_dialog = true;
            state.confirm_overwrite = false;
            if state.saved_sequences.is_empty() {
                state.save_mode = SaveTargetMode::New;
                state.overwrite_index = None;
            } else {
                let pos = state.saved_sequences.iter().position(|s| s.name == state.sequence_name);
                state.overwrite_index = Some(pos.unwrap_or(0));
            }
            state.draft_sequence_name = state.sequence_name.clone();
            state.info(tr.status_choose_save_mode);
        }
        Message::CancelSaveDialog => {
            state.show_save_dialog = false;
            state.confirm_overwrite = false;
            state.info(tr.status_save_cancelled);
        }
        Message::SelectSaveMode(mode) => {
            state.save_mode = mode;
            state.confirm_overwrite = false;
        }
        Message::SetDraftSequenceName(name) => state.draft_sequence_name = name,
        Message::SelectOverwriteIndex(i) => {
            state.overwrite_index = Some(i);
            state.confirm_overwrite = false;
        }
        Message::ToggleConfirmOverwrite => state.confirm_overwrite = !state.confirm_overwrite,
        Message::ConfirmSaveSequence => confirm_save_sequence(state),

        Message::RefreshWindows => refresh_windows(state),
        Message::ToggleTarget(handle) => {
            let Some(window) = state.windows.iter().find(|w| w.handle == handle) else {
                return;
            };
            if let Some(reason) = &window.blocked_reason {
                let reason = reason.clone();
                state.alert(reason);
            } else if state.selected_windows.insert(handle) {
                state.info(tr.status_target_selected);
            } else {
                state.selected_windows.remove(&handle);
                for a in state.actions.iter_mut().filter(|a| a.target_handle == Some(handle)) {
                    a.target_handle = None;
                }
                state.info(tr.status_target_deselected);
            }
        }
        Message::ClearTargets => {
            state.selected_windows.clear();
            for a in &mut state.actions {
                a.target_handle = None;
            }
            state.info(tr.status_targets_cleared);
        }
        Message::PickCursorPosition(i) => start_cursor_capture(state, i),

        Message::SetTheme(theme) => {
            state.selected_theme = theme;
            state.mascot_seed = next_mascot_seed(Some(state.mascot_seed));
            state.report(persist_settings_to_disk(state), tr.status_theme_saved);
        }
        Message::SetLanguage(language) => {
            state.language = language;
            i18n::set_current(language);
            state.report(persist_settings_to_disk(state), i18n::t(language).status_lang_updated);
        }
        Message::BeginEditHotkey(target) => {
            state.capturing_key = Some(target);
            state.info(f(msg().key_listening_status, &[&tr.hotkey_listening_btn]));
        }
        Message::CapturedHotkey(key_name) => {
            let key = key_name.trim();
            let Some(target) = state.capturing_key.filter(|_| !key.is_empty()) else { return };
            if key == "Escape" {
                state.capturing_key = None;
                return state.info(msg().key_change_cancelled);
            }
            if !platform::is_supported_hotkey(key) {
                return state.alert(f(msg().key_not_usable, &[&key]));
            }
            match target {
                KeyCapture::StartHotkey => set_hotkey(state, Hotkey::StartStop, key),
                KeyCapture::RecordHotkey => set_hotkey(state, Hotkey::Record, key),
                KeyCapture::StepKey(i) => {
                    state.capturing_key = None;
                    edit_action(state, i, |a| a.key = key.to_string());
                    state.info(f(msg().step_presses, &[&(i + 1), &key]));
                }
            }
        }
        Message::ResetDefaultHotkey(which) => {
            let key = if which == Hotkey::StartStop { DEFAULT_HOTKEY } else { DEFAULT_RECORD_HOTKEY };
            set_hotkey(state, which, key);
        }
        Message::ToggleMinimizeToTrayOnClose => {
            state.minimize_to_tray_on_close = !state.minimize_to_tray_on_close;
            state.close_choice_made = true;
            let enabled = state.minimize_to_tray_on_close;
            platform::set_tray_minimize_enabled(enabled);
            let ok = if enabled { tr.status_tray_enabled } else { tr.status_tray_disabled };
            state.report(persist_settings_to_disk(state), ok);
        }
        Message::HandleWindowCloseRequested => {
            if platform::is_minimized_to_tray() {
                return;
            }
            // The first time, ask whether closing should minimize or exit (changeable in Settings).
            if !state.close_choice_made {
                state.show_close_prompt = true;
                return;
            }
            close_window(state);
        }
        Message::ChooseCloseAction(to_tray) => {
            state.show_close_prompt = false;
            state.minimize_to_tray_on_close = to_tray;
            state.close_choice_made = true;
            platform::set_tray_minimize_enabled(to_tray);
            if let Err(e) = persist_settings_to_disk(state) {
                state.alert(e);
            }
            close_window(state);
        }
        Message::DismissClosePrompt => state.show_close_prompt = false,
        Message::MinimizeToTray => {
            if platform::minimize_app_to_tray() {
                state.info(tr.status_minimized_to_tray);
            }
        }
        // Window tasks are run by `update_with_tasks`.
        Message::DragWindow | Message::MinimizeToTaskbar => {}
        Message::ExportSequences => {
            state.saved_sequences = load_saved_sequences_from_disk();
            let Some(path) = platform::pick_json_file(true, EXPORT_SEQUENCES_FILE) else {
                return state.info(msg().export_cancelled);
            };
            let n = state.saved_sequences.len();
            let result = write_json(PathBuf::from(&path), &state.saved_sequences);
            state.report(result, f(msg().exported, &[&n, &path]));
        }
        Message::RequestImportSequences => {
            let Some(path) = platform::pick_json_file(false, "") else {
                return state.info(tr.status_import_cancelled);
            };
            if state.saved_sequences.is_empty() {
                state.saved_sequences = load_saved_sequences_from_disk();
            }
            if state.saved_sequences.is_empty() {
                apply_imported_sequences_from_path(state, &path);
            } else {
                state.pending_import_path = Some(path);
                state.show_import_overwrite_warning = true;
                state.alert(tr.status_import_warning);
            }
        }
        Message::ConfirmImportAndReplaceSequences => match state.pending_import_path.clone() {
            Some(path) => apply_imported_sequences_from_path(state, &path),
            None => {
                state.show_import_overwrite_warning = false;
                state.alert(msg().no_import_file);
            }
        },
        Message::CancelImportSequences => {
            state.show_import_overwrite_warning = false;
            state.pending_import_path = None;
            state.info(tr.status_import_cancelled);
        }

        Message::SetRunMode(mode) => {
            if state.is_running {
                return state.alert(msg().stop_before_mode);
            }
            state.run_mode = mode;
            state.info(match mode {
                RunMode::Sequential => tr.explain_one_by_one,
                RunMode::IndependentTimers => tr.explain_each_alone,
            });
        }
        Message::SelectLimitMode(mode) => {
            if state.is_running {
                return state.alert(msg().stop_before_limit);
            }
            if state.limit_mode != mode {
                state.limit_mode = mode;
                // Switching clears the value of the option that was just deselected.
                match mode {
                    LimitMode::Time => state.repeat_count.clear(),
                    LimitMode::Repeats => state.duration_minutes.clear(),
                }
            }
        }
        Message::SetDurationMinutes(v) if state.limit_mode == LimitMode::Time => state.duration_minutes = v,
        Message::SetRepeatCount(v) if state.limit_mode == LimitMode::Repeats => state.repeat_count = v,
        Message::SetDurationMinutes(_) | Message::SetRepeatCount(_) => {}
        Message::StartClicking => start_clicking(state),
        Message::StopClicking => stop_engine(state),
        Message::PollEngine => poll_engine(state),
    }
}

fn edit_action(state: &mut RetroClick, index: usize, f: impl FnOnce(&mut ClickAction)) {
    if let Some(action) = state.actions.get_mut(index) {
        f(action);
    }
}

fn set_hotkey(state: &mut RetroClick, which: Hotkey, key: &str) {
    state.capturing_key = None;
    let (label, other) = match which {
        Hotkey::StartStop => (&mut state.hotkey_label, &state.record_hotkey_label),
        Hotkey::Record => (&mut state.record_hotkey_label, &state.hotkey_label),
    };
    if other.eq_ignore_ascii_case(key) {
        return state.alert(f(msg().hotkey_taken, &[&key]));
    }
    *label = key.to_string();
    platform::set_global_hotkey(which, key);
    state.report(persist_settings_to_disk(state), f(msg().hotkey_set, &[&key]));
}

/// Keeps the step that Record writes into pointing at the same step after the list
/// changed (moved or deleted; `None` = that step is gone, so a new one is made).
fn remap_steps(state: &mut RetroClick, map: impl Fn(usize) -> Option<usize>) {
    state.record_step = state.record_step.and_then(&map);
    if let Some(rec) = &mut state.recording {
        rec.step = rec.step.and_then(&map);
    }
}

/// The window's X: minimize to the tray when that is the chosen setting, else exit.
fn close_window(state: &mut RetroClick) {
    if platform::is_tray_minimize_enabled() && platform::minimize_app_to_tray() {
        state.info(i18n::t(state.language).status_minimized_to_tray);
    } else {
        // exit_on_close_request is off, so a normal close has to stop the app explicitly.
        stop_engine(state);
        platform::cleanup_before_exit();
        std::process::exit(0);
    }
}

/// Target for a new step: the selected window when exactly one is selected, else all.
fn default_step_target(state: &RetroClick) -> Option<usize> {
    let only = state.selected_windows.iter().next().copied();
    only.filter(|_| state.selected_windows.len() == 1)
}

/// Starts or stops recording (record hotkey or button).
fn toggle_recording(state: &mut RetroClick) {
    if let Some(rec) = state.recording.take() {
        let (events, length_ms) = platform::stop_recording();
        if events.is_empty() {
            return state.alert(msg().nothing_recorded);
        }
        let step = rec.step.filter(|&i| state.actions.get(i).is_some_and(|a| a.kind == StepKind::Record));
        let index = step.unwrap_or_else(|| {
            // A new step plays back on the window it was recorded in (cycle Target for all).
            let action = ClickAction::new(StepKind::Record, Some(rec.target));
            state.actions.push(action);
            state.actions.len() - 1
        });
        let n = events.len();
        state.actions[index].recording = events;
        state.actions[index].recording_ms = length_ms;
        state.record_step = Some(index);
        let secs = state.actions[index].recording_secs();
        return state.info(f(msg().recorded, &[&n, &format!("{secs:.1}"), &(index + 1)]));
    }

    if state.is_running {
        return state.alert(msg().stop_before_record);
    }
    let step = state.record_step.filter(|&i| state.actions.get(i).is_some_and(|a| a.kind == StepKind::Record));
    let selected = ordered_selected_targets(state);
    let preferred = step.and_then(|i| state.actions[i].target_handle).filter(|h| selected.contains(h));
    let Some(target) = preferred.or(selected.first().copied()) else {
        return state.alert(msg().select_target_record);
    };
    if let Err(e) = platform::start_recording(target) {
        return state.alert(f(msg().record_failed, &[&e]));
    }
    state.recording = Some(ActiveRecording { step, target });
    let hotkey = state.record_hotkey_display();
    let text = match step {
        Some(i) => f(msg().recording_into_step, &[&(i + 1), &hotkey]),
        None => f(msg().recording_into_new, &[&hotkey]),
    };
    state.info(text);
}

fn stop_engine(state: &mut RetroClick) {
    if let Some(engine) = &state.engine {
        engine.cancel.store(true, Relaxed);
        state.info(i18n::t(state.language).status_stopping);
    }
}

fn delete_saved_sequence(state: &mut RetroClick, index: usize) {
    if index >= state.saved_sequences.len() {
        state.pending_delete_index = None;
        return state.alert(msg().seq_not_found);
    }
    // The first click arms the delete; a second click on the same item confirms it.
    if state.pending_delete_index != Some(index) {
        state.pending_delete_index = Some(index);
        let name = &state.saved_sequences[index].name;
        let text = f(msg().delete_armed, &[name]);
        return state.alert(text);
    }

    state.pending_delete_index = None;
    let removed = state.saved_sequences.remove(index);
    match persist_saved_sequences_to_disk(&state.saved_sequences) {
        Ok(()) => {
            if state.sequence_name == removed.name {
                state.sequence_name.clear();
            }
            state.info(f(msg().deleted, &[&removed.name]));
        }
        Err(err) => {
            state.saved_sequences.insert(index, removed);
            state.alert(err);
        }
    }
}

fn confirm_save_sequence(state: &mut RetroClick) {
    let is_new = state.save_mode == SaveTargetMode::New;
    let idx = if is_new {
        let name = state.draft_sequence_name.trim().to_string();
        if name.is_empty() {
            return state.alert(msg().name_empty);
        }
        if state.saved_sequences.iter().any(|s| s.name.eq_ignore_ascii_case(&name)) {
            return state.alert(f(msg().name_exists, &[&name]));
        }
        state.saved_sequences.push(SavedSequence { name, actions: Vec::new() });
        state.saved_sequences.len() - 1
    } else {
        let Some(idx) = state.overwrite_index.filter(|&i| i < state.saved_sequences.len()) else {
            return state.alert(msg().select_overwrite);
        };
        if !state.confirm_overwrite {
            return state.alert(msg().confirm_overwrite_first);
        }
        idx
    };

    let backup = std::mem::replace(&mut state.saved_sequences[idx].actions, state.actions.clone());
    let name = state.saved_sequences[idx].name.clone();
    match persist_saved_sequences_to_disk(&state.saved_sequences) {
        Ok(()) => {
            state.info(f(if is_new { msg().saved_new } else { msg().overwrote }, &[&name]));
            state.sequence_name = name;
            state.show_save_dialog = false;
            state.confirm_overwrite = false;
        }
        Err(err) => {
            if is_new {
                state.saved_sequences.pop();
            } else {
                state.saved_sequences[idx].actions = backup;
            }
            state.alert(err);
        }
    }
}

/// Selected, usable targets in window-list order (the order shown to the user).
fn ordered_selected_targets(state: &RetroClick) -> Vec<usize> {
    state
        .windows
        .iter()
        .filter(|w| w.blocked_reason.is_none() && state.selected_windows.contains(&w.handle))
        .map(|w| w.handle)
        .collect()
}

fn start_cursor_capture(state: &mut RetroClick, action_index: usize) {
    let Some(action) = state.actions.get(action_index) else {
        return state.alert(msg().action_gone);
    };
    let selected = ordered_selected_targets(state);
    if selected.is_empty() {
        return state.alert(msg().select_target_capture);
    }
    let queue = match action.target_handle {
        Some(h) if selected.contains(&h) => vec![h],
        _ => selected,
    };
    let total = queue.len();
    state.pending_capture = Some(PendingCursorCapture {
        action_index,
        queue,
        current_pos: 0,
        ready_at: Instant::now() + Duration::from_secs(3),
    });
    state.info(f(msg().capturing, &[&total, &(action_index + 1)]));
}

fn poll_cursor_capture(state: &mut RetroClick) {
    let Some(p) = &state.pending_capture else {
        return;
    };
    if Instant::now() < p.ready_at {
        return;
    }
    let (action_index, pos, total, handle) = (p.action_index, p.current_pos, p.queue.len(), p.queue[p.current_pos]);

    let captured =
        platform::cursor_position_for_window(handle).map_err(|e| f(msg().capture_failed, &[&e])).and_then(|(x, y)| {
            let (w, h) = platform::client_size(handle).map_err(|e| f(msg().capture_failed, &[&e]))?;
            if x >= 0 && y >= 0 && x < w && y < h { Ok((x, y)) } else { Err(f(msg().capture_outside, &[&x, &y])) }
        });
    let (x, y) = match captured {
        Ok(xy) => xy,
        Err(err) => {
            state.pending_capture = None;
            return state.alert(err);
        }
    };

    let Some(action) = state.actions.get_mut(action_index) else {
        state.pending_capture = None;
        return state.alert(msg().action_gone);
    };
    action.x = x.to_string();
    action.y = y.to_string();
    if total == 1 {
        action.target_handle = Some(handle);
    }

    if pos + 1 < total {
        if let Some(p) = &mut state.pending_capture {
            p.current_pos += 1;
            p.ready_at = Instant::now() + Duration::from_secs(3);
        }
        state.info(f(msg().capture_next, &[&(pos + 1), &total, &x, &y, &(pos + 2)]));
    } else {
        state.pending_capture = None;
        state.info(f(msg().captured, &[&x, &y, &(action_index + 1)]));
    }
}

fn refresh_windows(state: &mut RetroClick) {
    match platform::list_windows() {
        Ok(windows) => {
            let available: HashSet<usize> =
                windows.iter().filter(|w| w.blocked_reason.is_none()).map(|w| w.handle).collect();
            state.selected_windows.retain(|h| available.contains(h));
            for a in &mut state.actions {
                if a.target_handle.is_some_and(|h| !state.selected_windows.contains(&h)) {
                    a.target_handle = None;
                }
            }
            let count = windows.len();
            state.windows = windows;
            state.info(f(msg().windows_found, &[&count]));
        }
        Err(e) => state.alert(f(msg().windows_failed, &[&e])),
    }
}

/// Run length for the Time limit (`None` = unlimited, entered as 0).
fn parse_duration_limit(raw: &str) -> Result<Option<Duration>, String> {
    let raw = raw.trim();
    if raw.is_empty() {
        return Err(msg().need_duration.into());
    }
    let minutes = raw.parse::<f64>().ok().filter(|m| m.is_finite() && (0.0..=1440.0).contains(m));
    let minutes = minutes.ok_or_else(|| msg().bad_duration.to_string())?;
    Ok((minutes > 0.0).then(|| Duration::from_secs_f64(minutes * 60.0)))
}

fn parse_repeat_limit(raw: &str) -> Result<usize, String> {
    let raw = raw.trim();
    if raw.is_empty() {
        return Err(msg().need_repeats.into());
    }
    match raw.parse::<usize>() {
        Ok(n) if (1..=1_000_000).contains(&n) => Ok(n),
        _ => Err(msg().bad_repeats.into()),
    }
}

/// Turns the editor steps into a flat list of inputs. A click becomes button down + up,
/// a key becomes key down + up, and a recording becomes its events with their timing.
/// Click and key steps wait their delay after the last input; a recording waits until
/// the moment it was stopped.
fn parse_actions(actions: &[ClickAction], targets: &[usize]) -> Result<Vec<ParsedAction>, String> {
    let only_target = (targets.len() == 1).then(|| targets[0]);
    let mut out = Vec::new();
    for (i, a) in actions.iter().enumerate() {
        let n = i + 1;
        let delay = || {
            let d = a.delay_ms.trim().parse::<u64>().ok().filter(|d| (MIN_DELAY_MS..=600_000).contains(d));
            d.ok_or_else(|| f(msg().bad_delay, &[&n]))
        };
        // A specific target only counts while it is still selected; with one target, use it.
        let target_handle = a.target_handle.filter(|h| targets.contains(h)).or(only_target);
        let step = |event, delay_ms| ParsedAction { event, delay_ms, target_handle };

        match a.kind {
            StepKind::Click => {
                let coord = |v: &str| v.trim().parse::<i32>().ok().filter(|c| *c >= 0);
                let (Some(x), Some(y)) = (coord(&a.x), coord(&a.y)) else {
                    return Err(f(msg().bad_xy, &[&n]));
                };
                let button = if a.right_button { MouseButton::Right } else { MouseButton::Left };
                out.push(step(InputEvent::Click { button, x, y }, delay()?));
            }
            StepKind::Key => {
                let vk = platform::vk_for_label(&a.key) as u16;
                if vk == 0 {
                    return Err(f(msg().need_key, &[&n]));
                }
                out.push(step(InputEvent::KeyDown { vk }, 0));
                out.push(step(InputEvent::KeyUp { vk }, delay()?));
            }
            StepKind::Record => {
                if a.recording.is_empty() {
                    return Err(f(msg().need_recording, &[&n]));
                }
                // Wait until the moment recording stopped (older files: their old delay),
                // at least 1 ms so the engine never spins on a 0 ms loop.
                let last = a.recording.last().map_or(0, |e| e.at_ms);
                let tail =
                    if a.recording_ms > 0 { a.recording_ms.saturating_sub(last) } else { delay().unwrap_or(1) as u32 };
                let end = last.saturating_add(tail.max(1));
                for (k, e) in a.recording.iter().enumerate() {
                    let next = a.recording.get(k + 1).map_or(end, |next| next.at_ms);
                    let gap = u64::from(next.saturating_sub(e.at_ms));
                    out.push(step(e.event, gap));
                }
            }
        }
    }
    Ok(out)
}

fn start_clicking(state: &mut RetroClick) {
    if state.is_running {
        return state.alert(msg().already_running);
    }
    if state.recording.is_some() {
        return state.alert(msg().stop_recording_first);
    }
    if state.actions.is_empty() {
        return state.alert(msg().need_steps);
    }
    let limits = match state.limit_mode {
        LimitMode::Time => parse_duration_limit(&state.duration_minutes).map(|d| (d, None)),
        LimitMode::Repeats => parse_repeat_limit(&state.repeat_count).map(|n| (None, Some(n))),
    };
    let (run_length, max_repeats) = match limits {
        Ok(l) => l,
        Err(e) => return state.alert(e),
    };

    let targets = ordered_selected_targets(state);
    if targets.is_empty() {
        return state.alert(msg().need_target);
    }
    if let Some(&gone) = targets.iter().find(|&&h| platform::validate_target(h).is_err()) {
        return state.alert(f(msg().target_gone, &[&gone]));
    }
    // Take the targets out of Windows' "Efficiency mode" so they keep working in the background.
    for &h in &targets {
        platform::unthrottle_target(h);
    }
    let actions = match parse_actions(&state.actions, &targets) {
        Ok(a) => a,
        Err(e) => return state.alert(e),
    };
    let screen = match platform::screen_size() {
        Ok(s) => s,
        Err(e) => return state.alert(f(msg().system_error, &[&e])),
    };

    let deadline = run_length.map(|d| Instant::now() + d);
    let plan = RunPlan { targets, actions, mode: state.run_mode, max_repeats, deadline, screen };
    let control = Arc::new(EngineControl {
        cancel: AtomicBool::new(false),
        active: AtomicBool::new(true),
        cycles_done: AtomicUsize::new(0),
        outcome: Mutex::new(None),
    });
    let thread_control = Arc::clone(&control);

    let spawned = thread::Builder::new()
        .name("retroclick-engine".into())
        .stack_size(256 * 1024) // the engine needs little stack; default is 2 MB
        .spawn(move || {
            let outcome = run_engine(&plan, &thread_control);
            if let Ok(mut slot) = thread_control.outcome.lock() {
                *slot = Some(outcome);
            }
            thread_control.active.store(false, Relaxed);
        });

    match spawned {
        Ok(_) => {
            let tr = i18n::t(state.language);
            state.engine = Some(control);
            state.is_running = true;
            platform::set_clicker_running(true);
            state.is_unlimited_run = run_length.is_none() && max_repeats.is_none();
            state.run_deadline = deadline;
            state.run_length = run_length;
            state.run_total_repeats = max_repeats;
            state.info(if run_length.is_some() { tr.status_running_timed } else { tr.status_running_unlimited });
        }
        Err(e) => state.alert(f(msg().system_error, &[&e])),
    }
}

// ------------------------------------------------------------------ engine thread
// Errors double as the run outcome: "stopped", "duration_finished" or a message.

fn run_engine(plan: &RunPlan, ctl: &EngineControl) -> String {
    let result = match plan.mode {
        RunMode::Sequential => run_sequential(plan, ctl),
        RunMode::IndependentTimers => run_independent(plan, ctl),
    };
    // A run that ends half-way through a key step or a recording lets go of what it held.
    platform::release_held_inputs();
    result.err().unwrap_or_else(|| "completed".into())
}

/// Ends the run when it was stopped, its time is up, or the screen size changed.
fn guard(plan: &RunPlan, ctl: &EngineControl) -> Result<(), String> {
    if ctl.cancel.load(Relaxed) {
        return Err("stopped".into());
    }
    if plan.deadline.is_some_and(|end| Instant::now() >= end) {
        return Err("duration_finished".into());
    }
    if platform::screen_size().map_err(|e| f(msg().system_error, &[&e]))? != plan.screen {
        return Err(msg().display_changed.into());
    }
    Ok(())
}

fn click(handle: usize, a: &ParsedAction) -> Result<(), String> {
    platform::validate_target(handle).map_err(|_| f(msg().target_gone, &[&handle]))?;
    platform::post_input(handle, a.event).map_err(|e| f(msg().system_error, &[&e]))
}

/// Sleeps `ms` while still reacting to stop / deadline / screen change.
fn wait(plan: &RunPlan, ctl: &EngineControl, ms: u64) -> Result<(), String> {
    let end = Instant::now() + Duration::from_millis(ms);
    loop {
        guard(plan, ctl)?;
        let left = end.saturating_duration_since(Instant::now());
        if left.is_zero() {
            return Ok(());
        }
        thread::sleep(left.min(ENGINE_SLICE));
    }
}

/// "One by one": click 1 on its target(s), wait, click 2, wait, ... then repeat.
fn run_sequential(plan: &RunPlan, ctl: &EngineControl) -> Result<(), String> {
    for cycle in 1.. {
        for a in &plan.actions {
            guard(plan, ctl)?;
            match a.target_handle {
                Some(h) => click(h, a)?,
                None => plan.targets.iter().try_for_each(|&h| click(h, a))?,
            }
            wait(plan, ctl, a.delay_ms)?;
        }
        ctl.cycles_done.store(cycle, Relaxed);
        if plan.max_repeats.is_some_and(|max| cycle >= max) {
            break;
        }
    }
    Ok(())
}

/// "Each window alone": every target walks through its own actions with its own
/// delays, without waiting for the other targets.
fn run_independent(plan: &RunPlan, ctl: &EngineControl) -> Result<(), String> {
    struct Lane {
        handle: usize,
        steps: Vec<ParsedAction>,
        pos: usize,
        due: Instant,
        cycles: usize,
    }

    let start = Instant::now();
    let limit = plan.max_repeats.unwrap_or(usize::MAX);
    let mut lanes: Vec<Lane> = plan
        .targets
        .iter()
        .map(|&handle| Lane {
            handle,
            steps: plan.actions.iter().filter(|a| a.target_handle.is_none_or(|h| h == handle)).copied().collect(),
            pos: 0,
            due: start,
            cycles: 0,
        })
        .filter(|lane| !lane.steps.is_empty())
        .collect();

    while lanes.iter().any(|l| l.cycles < limit) {
        guard(plan, ctl)?;
        let now = Instant::now();
        for lane in lanes.iter_mut().filter(|l| l.cycles < limit && now >= l.due) {
            let a = lane.steps[lane.pos];
            click(lane.handle, &a)?;
            lane.due = now + Duration::from_millis(a.delay_ms);
            lane.pos += 1;
            if lane.pos == lane.steps.len() {
                lane.pos = 0;
                lane.cycles += 1;
            }
        }
        // A cycle counts as done once every window has finished it.
        ctl.cycles_done.store(lanes.iter().map(|l| l.cycles).min().unwrap_or(0), Relaxed);

        if let Some(next) = lanes.iter().filter(|l| l.cycles < limit).map(|l| l.due).min() {
            thread::sleep(next.saturating_duration_since(Instant::now()).min(ENGINE_SLICE));
        }
    }
    Ok(())
}

// ------------------------------------------------------------------ UI tick

fn poll_engine(state: &mut RetroClick) {
    if platform::take_hotkey_press(Hotkey::StartStop) && state.capturing_key.is_none() {
        if state.is_running { stop_engine(state) } else { start_clicking(state) }
    }
    if platform::take_hotkey_press(Hotkey::Record) && state.capturing_key.is_none() {
        toggle_recording(state);
    }

    if platform::take_tray_restored() {
        let tr = i18n::t(state.language);
        let msg = format!("{}{}{}", tr.status_ready_prefix, state.hotkey_display(), tr.status_ready_suffix);
        state.info(msg);
    }

    let now = Instant::now();
    if now.duration_since(state.last_dhikr_swap) >= Duration::from_secs(30) {
        state.dhikr_index = rand_other(DHIKR_COUNT, 6_364_136_223_846_793_005, Some(state.dhikr_index));
        state.last_dhikr_swap = now;
    }
    // 600 ms is a whole number of UI ticks (100 ms busy / 200 ms idle).
    if now.duration_since(state.last_blink_toggle) >= Duration::from_millis(600) {
        state.dhikr_blink_on = !state.dhikr_blink_on;
        state.last_blink_toggle = now;
    }

    poll_cursor_capture(state);

    let Some(engine) = &state.engine else { return };
    if engine.active.load(Relaxed) {
        return;
    }
    let outcome = engine.outcome.lock().ok().and_then(|mut slot| slot.take());

    state.is_running = false;
    platform::set_clicker_running(false);
    state.is_unlimited_run = false;
    state.run_deadline = None;
    state.run_length = None;
    state.run_total_repeats = None;
    state.engine = None;

    let tr = i18n::t(state.language);
    match outcome.as_deref().unwrap_or("engine_stopped") {
        "stopped" => state.info(tr.status_stopped),
        "duration_finished" => {
            platform::notify("RetroClicker", i18n::msg().notify_time_done);
            state.info(tr.status_duration_finished)
        }
        "completed" => {
            platform::notify("RetroClicker", i18n::msg().notify_repeats_done);
            state.info(tr.status_seq_completed)
        }
        "engine_stopped" => state.info(tr.status_engine_stopped),
        error => state.alert(error.to_string()),
    }
}