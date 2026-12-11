//! The window: Welcome → Select → Check → Pack → Done.
//!
//! Look: flat, square, IBM Plex type, neutral greys and one blue
//! (in the spirit of the open Carbon design language; no branding).

use crate::pack::{self, Event, Report, RunResult};
use crate::i18n::{self, t, tf, tn};
use crate::pdfreport;
use crate::resolve;
use crate::swfile;
use crate::update;
use eframe::egui::{
    self, text::LayoutJob, Align2, Color32, ColorImage, CornerRadius, FontFamily, FontId, Margin, Pos2, Rect, Sense,
    Stroke, StrokeKind, TextureHandle, Vec2,
};
use std::collections::{BTreeSet, HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{channel, Receiver, Sender};
use std::sync::Arc;
use std::time::{Instant, SystemTime};

// ---------------------------------------------------------------- tokens

/// Colours for one theme. Painted code reads them through `c()`.
#[allow(non_snake_case)]
struct Pal {
    BG: Color32,
    LAYER: Color32,
    LAYER_HOVER: Color32,
    LAYER_SELECTED: Color32,
    BORDER: Color32,
    BORDER_STRONG: Color32,
    TEXT: Color32,
    TEXT2: Color32,
    TEXT_OFF: Color32,
    BLUE: Color32,
    BLUE_HOVER: Color32,
    LINK: Color32,
    HEADER: Color32,
    SECONDARY: Color32,
    SECONDARY_HOVER: Color32,
    DISABLED: Color32,
    GREEN: Color32,
    RED: Color32,
    TAB_HOVER: Color32,
    SELECTION: Color32,
    TAG_GREEN: (Color32, Color32),
    TAG_RED: (Color32, Color32),
    TAG_GRAY: (Color32, Color32),
    TAG_BLUE: (Color32, Color32),
    WARN_BG: Color32,
}

const LIGHT_PAL: Pal = Pal {
    BG: Color32::from_rgb(0xf4, 0xf4, 0xf4),
    LAYER: Color32::from_rgb(0xff, 0xff, 0xff),
    LAYER_HOVER: Color32::from_rgb(0xe8, 0xe8, 0xe8),
    LAYER_SELECTED: Color32::from_rgb(0xe0, 0xe0, 0xe0),
    BORDER: Color32::from_rgb(0xe0, 0xe0, 0xe0),
    BORDER_STRONG: Color32::from_rgb(0x8d, 0x8d, 0x8d),
    TEXT: Color32::from_rgb(0x16, 0x16, 0x16),
    TEXT2: Color32::from_rgb(0x52, 0x52, 0x52),
    TEXT_OFF: Color32::from_rgb(0x8d, 0x8d, 0x8d),
    BLUE: Color32::from_rgb(0x0f, 0x62, 0xfe),
    BLUE_HOVER: Color32::from_rgb(0x00, 0x50, 0xe6),
    LINK: Color32::from_rgb(0x0f, 0x62, 0xfe),
    HEADER: Color32::from_rgb(0x16, 0x16, 0x16),
    SECONDARY: Color32::from_rgb(0x39, 0x39, 0x39),
    SECONDARY_HOVER: Color32::from_rgb(0x47, 0x47, 0x47),
    DISABLED: Color32::from_rgb(0xc6, 0xc6, 0xc6),
    GREEN: Color32::from_rgb(0x24, 0xa1, 0x48),
    RED: Color32::from_rgb(0xda, 0x1e, 0x28),
    TAB_HOVER: Color32::from_rgb(0xd1, 0xd1, 0xd1),
    SELECTION: Color32::from_rgb(0xd0, 0xe2, 0xff),
    TAG_GREEN: (Color32::from_rgb(0xa7, 0xf0, 0xba), Color32::from_rgb(0x0e, 0x60, 0x27)),
    TAG_RED: (Color32::from_rgb(0xff, 0xd7, 0xd9), Color32::from_rgb(0xa2, 0x19, 0x1f)),
    TAG_GRAY: (Color32::from_rgb(0xe0, 0xe0, 0xe0), Color32::from_rgb(0x16, 0x16, 0x16)),
    TAG_BLUE: (Color32::from_rgb(0xd0, 0xe2, 0xff), Color32::from_rgb(0x00, 0x43, 0xce)),
    WARN_BG: Color32::from_rgb(0xff, 0xf8, 0xe1),
};

const DARK_PAL: Pal = Pal {
    BG: Color32::from_rgb(0x16, 0x16, 0x16),
    LAYER: Color32::from_rgb(0x26, 0x26, 0x26),
    LAYER_HOVER: Color32::from_rgb(0x33, 0x33, 0x33),
    LAYER_SELECTED: Color32::from_rgb(0x39, 0x39, 0x39),
    BORDER: Color32::from_rgb(0x39, 0x39, 0x39),
    BORDER_STRONG: Color32::from_rgb(0x6f, 0x6f, 0x6f),
    TEXT: Color32::from_rgb(0xf4, 0xf4, 0xf4),
    TEXT2: Color32::from_rgb(0xc6, 0xc6, 0xc6),
    TEXT_OFF: Color32::from_rgb(0x8d, 0x8d, 0x8d),
    BLUE: Color32::from_rgb(0x0f, 0x62, 0xfe),
    BLUE_HOVER: Color32::from_rgb(0x00, 0x50, 0xe6),
    LINK: Color32::from_rgb(0x78, 0xa9, 0xff),
    HEADER: Color32::from_rgb(0x16, 0x16, 0x16),
    SECONDARY: Color32::from_rgb(0x6f, 0x6f, 0x6f),
    SECONDARY_HOVER: Color32::from_rgb(0x5e, 0x5e, 0x5e),
    DISABLED: Color32::from_rgb(0x52, 0x52, 0x52),
    GREEN: Color32::from_rgb(0x42, 0xbe, 0x65),
    RED: Color32::from_rgb(0xfa, 0x4d, 0x56),
    TAB_HOVER: Color32::from_rgb(0x47, 0x47, 0x47),
    SELECTION: Color32::from_rgb(0x00, 0x43, 0xce),
    TAG_GREEN: (Color32::from_rgb(0x04, 0x43, 0x17), Color32::from_rgb(0xa7, 0xf0, 0xba)),
    TAG_RED: (Color32::from_rgb(0x75, 0x0e, 0x13), Color32::from_rgb(0xff, 0xd7, 0xd9)),
    TAG_GRAY: (Color32::from_rgb(0x39, 0x39, 0x39), Color32::from_rgb(0xf4, 0xf4, 0xf4)),
    TAG_BLUE: (Color32::from_rgb(0x00, 0x2d, 0x9c), Color32::from_rgb(0xd0, 0xe2, 0xff)),
    WARN_BG: Color32::from_rgb(0x3d, 0x33, 0x0f),
};

static DARK_ON: AtomicBool = AtomicBool::new(false);

fn pal() -> &'static Pal {
    if DARK_ON.load(Ordering::Relaxed) {
        &DARK_PAL
    } else {
        &LIGHT_PAL
    }
}

const PAD_X: i8 = 32;

fn sans(size: f32) -> FontId {
    FontId::new(size, FontFamily::Proportional)
}
fn semi(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name("semi".into()))
}
fn light(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name("light".into()))
}
fn mono(size: f32) -> FontId {
    FontId::new(size, FontFamily::Monospace)
}

fn rt(text: impl Into<String>, font: FontId, color: Color32) -> egui::RichText {
    egui::RichText::new(text).font(font).color(color)
}

// ---------------------------------------------------------------- start

pub fn run() {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("SW Pack")
            .with_inner_size([1200.0, 820.0])
            .with_min_inner_size([980.0, 680.0])
            .with_icon(app_icon()),
        ..Default::default()
    };
    let r = eframe::run_native(
        "SW Pack",
        options,
        Box::new(|cc| {
            i18n::init(settings_file("lang").as_deref(), load_setting("language.txt").as_deref());
            setup(&cc.egui_ctx);
            Ok(Box::new(App::new()))
        }),
    );
    if let Err(e) = r {
        eprintln!("Could not open the window: {e}");
    }
}

fn app_icon() -> Arc<egui::IconData> {
    let png = include_bytes!("../packaging/icons/icon-256.png");
    let icon = image::load_from_memory_with_format(png, image::ImageFormat::Png)
        .map(|i| {
            let i = i.to_rgba8();
            egui::IconData { width: i.width(), height: i.height(), rgba: i.into_raw() }
        })
        .unwrap_or_default();
    Arc::new(icon)
}

// IBM Plex (SIL Open Font License), shared with the PDF report.
pub(crate) const FONT_REGULAR: &[u8] = include_bytes!("../assets/fonts/IBMPlexSans-Regular.ttf");
pub(crate) const FONT_SEMI: &[u8] = include_bytes!("../assets/fonts/IBMPlexSans-SemiBold.ttf");
pub(crate) const FONT_LIGHT: &[u8] = include_bytes!("../assets/fonts/IBMPlexSans-Light.ttf");
pub(crate) const FONT_MONO: &[u8] = include_bytes!("../assets/fonts/IBMPlexMono-Regular.ttf");

fn setup(ctx: &egui::Context) {
    let mut fonts = egui::FontDefinitions::default();
    let add = |f: &mut egui::FontDefinitions, name: &str, bytes: &'static [u8]| {
        f.font_data.insert(name.into(), Arc::new(egui::FontData::from_static(bytes)));
    };
    add(&mut fonts, "plex", FONT_REGULAR);
    add(&mut fonts, "plex-semi", FONT_SEMI);
    add(&mut fonts, "plex-light", FONT_LIGHT);
    add(&mut fonts, "plex-mono", FONT_MONO);
    let fallback: Vec<String> = fonts.families.get(&FontFamily::Proportional).cloned().unwrap_or_default();
    fonts.families.get_mut(&FontFamily::Proportional).unwrap().insert(0, "plex".into());
    fonts.families.get_mut(&FontFamily::Monospace).unwrap().insert(0, "plex-mono".into());
    for (fam, font) in [("semi", "plex-semi"), ("light", "plex-light")] {
        let mut v = vec![font.to_string()];
        v.extend(fallback.iter().cloned());
        fonts.families.insert(FontFamily::Name(fam.into()), v);
    }
    ctx.set_fonts(fonts);

    for (theme, pal) in [(egui::Theme::Light, &LIGHT_PAL), (egui::Theme::Dark, &DARK_PAL)] {
    ctx.style_mut_of(theme, |s| {
        use egui::TextStyle;
        s.text_styles.insert(TextStyle::Body, sans(14.0));
        s.text_styles.insert(TextStyle::Button, sans(14.0));
        s.text_styles.insert(TextStyle::Small, sans(12.0));
        s.text_styles.insert(TextStyle::Heading, light(28.0));
        s.text_styles.insert(TextStyle::Monospace, mono(12.0));
        s.spacing.item_spacing = Vec2::new(8.0, 8.0);
        s.spacing.interact_size.y = 32.0;
        s.spacing.icon_width = 16.0;
        s.spacing.icon_width_inner = 10.0;
        let v = &mut s.visuals;
        v.panel_fill = pal.BG;
        v.window_fill = pal.LAYER;
        v.extreme_bg_color = pal.LAYER;
        v.override_text_color = Some(pal.TEXT);
        v.selection.bg_fill = pal.SELECTION;
        v.dark_mode = theme == egui::Theme::Dark;
        v.window_stroke = Stroke::new(1.0, pal.BORDER);
        v.faint_bg_color = pal.LAYER_HOVER;
        v.selection.stroke = Stroke::new(1.0, pal.BLUE);
        v.hyperlink_color = pal.LINK;
        v.text_cursor.stroke = Stroke::new(1.5, pal.TEXT);
        for w in [&mut v.widgets.noninteractive, &mut v.widgets.inactive, &mut v.widgets.hovered, &mut v.widgets.active, &mut v.widgets.open] {
            w.corner_radius = CornerRadius::ZERO;
            w.expansion = 0.0;
        }
        v.widgets.inactive.bg_fill = pal.LAYER;
        v.widgets.inactive.weak_bg_fill = pal.LAYER;
        v.widgets.inactive.bg_stroke = Stroke::new(1.0, pal.TEXT);
        v.widgets.inactive.fg_stroke = Stroke::new(1.5, pal.TEXT);
        v.widgets.hovered.bg_fill = pal.LAYER_HOVER;
        v.widgets.hovered.weak_bg_fill = pal.LAYER_HOVER;
        v.widgets.hovered.bg_stroke = Stroke::new(1.0, pal.TEXT);
        v.widgets.hovered.fg_stroke = Stroke::new(1.5, pal.TEXT);
        v.widgets.active.bg_fill = pal.LAYER_SELECTED;
        v.widgets.active.weak_bg_fill = pal.LAYER_SELECTED;
        v.widgets.active.bg_stroke = Stroke::new(1.0, pal.TEXT);
        v.widgets.active.fg_stroke = Stroke::new(1.5, pal.TEXT);
        v.widgets.noninteractive.bg_stroke = Stroke::new(1.0, pal.BORDER);
        v.widgets.noninteractive.fg_stroke = Stroke::new(1.0, pal.TEXT);
        v.window_corner_radius = CornerRadius::ZERO;
        v.menu_corner_radius = CornerRadius::ZERO;
        s.interaction.selectable_labels = false;
    });
    }
    set_dark(ctx, load_setting("theme.txt").as_deref() == Some("dark"));
}

fn set_dark(ctx: &egui::Context, dark: bool) {
    DARK_ON.store(dark, Ordering::Relaxed);
    ctx.set_theme(if dark { egui::Theme::Dark } else { egui::Theme::Light });
}

// ---------------------------------------------------------------- state

#[derive(PartialEq, Clone, Copy)]
enum Stage {
    Welcome,
    Select,
    Checking,
    Check,
    /// Step 4 before writing: where to save and what to call each zip.
    Review,
    Packing,
    Done,
}

#[derive(PartialEq, Clone, Copy)]
enum Show {
    All,
    Problems,
    Complete,
    Old,
}

/// Filter on the pack history.
#[derive(PartialEq, Clone, Copy)]
enum PackedF {
    All,
    Never,
    Before,
    Changed,
}

/// Filter on when any file of the assembly last changed.
#[derive(PartialEq, Clone, Copy)]
enum AgeF {
    Any,
    Week,
    Month,
    Year,
    Older,
}

#[derive(PartialEq, Clone, Copy)]
enum SizeF {
    Any,
    Small,
    Medium,
    Large,
}

#[derive(PartialEq, Clone, Copy)]
enum MissShow {
    All,
    Big,
    Subs,
}

#[derive(PartialEq, Clone, Copy)]
enum MissSort {
    Size,
    Name,
}

/// Previews of missing files are keyed by the assembly that stores them and
/// the path saved there, joined by this character.
const MISS_SEP: char = '\u{1}';

fn missing_key(parent: &Path, saved: &str) -> PathBuf {
    PathBuf::from(format!("{}{MISS_SEP}{saved}", parent.display()))
}

fn split_missing_key(p: &Path) -> Option<(PathBuf, String)> {
    let s = p.to_string_lossy();
    let (a, b) = s.split_once(MISS_SEP)?;
    Some((PathBuf::from(a), b.to_string()))
}

fn saved_name(saved: &str) -> &str {
    saved.rsplit(['\\', '/']).next().unwrap_or(saved)
}

#[derive(Clone)]
struct Asm {
    path: PathBuf,
    name: String,
    dir: String,
}

enum Msg {
    Listing { assemblies: Vec<Asm>, parts: usize },
    Ev(Event),
    /// The check, and the newest change (unix seconds) among the files of each assembly.
    Checked(RunResult, HashMap<PathBuf, i64>),
    Packed(RunResult, Option<String>),
    Preview(PathBuf, Option<ColorImage>),
    Update(Result<Option<update::Release>, String>, bool),
    Picked(PickFor, Vec<PathBuf>),
}

/// What a folder dialog was opened for.
#[derive(Clone, Copy)]
enum PickFor {
    Project,
    Extra,
    Dest,
}

/// State of the update check.
enum Upd {
    Idle,
    Checking,
    Latest,
    Failed,
    Available(update::Release),
}

struct Progress {
    n: usize,
    total: usize,
    name: String,
    file_n: usize,
    file_total: usize,
    file_name: String,
    file_from: String,
    zip_bytes: u64,
    done_bytes: u64,
    total_bytes: u64,
    finished: Vec<(String, usize, u64)>,
    started: Instant,
}

impl Progress {
    fn new(total: usize, total_bytes: u64) -> Progress {
        Progress {
            n: 0,
            total,
            name: String::new(),
            file_n: 0,
            file_total: 0,
            file_name: String::new(),
            file_from: String::new(),
            zip_bytes: 0,
            done_bytes: 0,
            total_bytes,
            finished: Vec::new(),
            started: Instant::now(),
        }
    }
}

struct App {
    stage: Stage,
    show_welcome_again: bool,

    /// Where the assemblies are (step 1).
    project: Option<PathBuf>,
    /// Extra folders to look in for parts (step 3), remembered.
    extra: Vec<PathBuf>,
    /// Every folder searched for parts: the project folder plus the extra ones.
    roots: Vec<PathBuf>,
    /// A pack run finished, so the Done step can be opened again.
    packed: bool,
    /// Set when a new zip format on the Pack page checks again: return there.
    back_to_review: bool,
    /// Zip names kept across that check.
    keep_names: HashMap<PathBuf, String>,
    format: pack::Format,
    assemblies: Vec<Asm>,
    part_count: usize,
    listing: bool,

    /// Recently chosen assembly folders, newest first.
    recent: Vec<PathBuf>,

    result: Option<RunResult>,
    /// Assemblies ticked on the check page: these are packed.
    pick: BTreeSet<PathBuf>,
    /// Tick the complete top assemblies after the next check.
    auto_pick: bool,
    /// Assemblies used inside another assembly of the check.
    is_sub: HashSet<PathBuf>,
    /// Newest change among the files of each assembly (unix seconds).
    newest: HashMap<PathBuf, i64>,
    /// When each assembly was last packed (unix seconds), remembered.
    history: HashMap<PathBuf, i64>,
    /// Checked assemblies that were not ticked, set aside while packing.
    rest: Vec<Report>,
    search: String,
    show: Show,
    tops_only: bool,
    f_packed: PackedF,
    f_age: AgeF,
    f_size: SizeF,
    expanded: Option<PathBuf>,
    /// A picture shown large.
    big_preview: Option<PathBuf>,
    miss_show: MissShow,
    miss_sort: MissSort,
    dest: Option<PathBuf>,

    progress: Progress,
    stop: Arc<AtomicBool>,
    error: Option<String>,
    log: Vec<String>,

    previews: HashMap<PathBuf, Option<TextureHandle>>,
    preview_pending: HashSet<PathBuf>,

    upd: Upd,
    upd_auto: bool,
    upd_banner: bool,
    dialog_open: bool,

    tx: Sender<Msg>,
    rx: Receiver<Msg>,
}

impl App {
    fn new() -> App {
        let (tx, rx) = channel();
        let mut app = App {
            stage: if load_setting("welcome_done.txt").is_some() { Stage::Select } else { Stage::Welcome },
            show_welcome_again: false,
            project: None,
            extra: Vec::new(),
            roots: Vec::new(),
            packed: false,
            back_to_review: false,
            keep_names: HashMap::new(),
            format: if load_setting("format.txt").as_deref() == Some("pack_and_go") { pack::Format::PackAndGo } else { pack::Format::Onshape },
            assemblies: Vec::new(),
            part_count: 0,
            listing: false,
            recent: load_setting("recent_folders.txt").unwrap_or_default().lines().map(PathBuf::from).filter(|p| p.is_dir()).collect(),
            result: None,
            pick: BTreeSet::new(),
            auto_pick: true,
            is_sub: HashSet::new(),
            newest: HashMap::new(),
            history: load_history(),
            rest: Vec::new(),
            search: String::new(),
            show: Show::All,
            tops_only: true,
            f_packed: PackedF::All,
            f_age: AgeF::Any,
            f_size: SizeF::Any,
            expanded: None,
            big_preview: None,
            miss_show: MissShow::All,
            miss_sort: MissSort::Size,
            dest: load_setting("destination.txt").map(PathBuf::from).filter(|p| p.is_dir()),
            progress: Progress::new(0, 0),
            stop: Arc::new(AtomicBool::new(false)),
            error: None,
            log: Vec::new(),
            previews: HashMap::new(),
            preview_pending: HashSet::new(),
            upd: Upd::Idle,
            upd_auto: load_setting("update_check.txt").as_deref() != Some("off"),
            upd_banner: false,
            dialog_open: false,
            tx,
            rx,
        };
        // 0.2/0.3 kept one list of search folders; its first entry was usually the project.
        let old: Vec<PathBuf> = load_setting("search_folders.txt").or_else(|| load_setting("last_folder.txt")).unwrap_or_default().lines().map(PathBuf::from).collect();
        let project = load_setting("project_folder.txt").map(PathBuf::from).or_else(|| old.first().cloned()).filter(|p| p.is_dir());
        app.extra = match load_setting("extra_folders.txt") {
            Some(e) => e.lines().map(PathBuf::from).filter(|p| p.is_dir()).collect(),
            None => old.iter().skip(1).filter(|p| p.is_dir()).cloned().collect(),
        };
        app.set_project(project);
        if app.upd_auto && update_due() {
            app.start_update_check(false);
        }
        app
    }

    /// Opens a folder dialog without blocking the window.
    ///
    /// A blocking dialog runs its own event loop inside our frame; on macOS a
    /// trackpad gesture in that loop re-enters the window code and aborts the
    /// app. The async dialog runs from the main run loop instead, and the
    /// answer comes back as a message.
    fn open_folder_dialog(&mut self, ctx: &egui::Context, purpose: PickFor, title: String, start: Option<PathBuf>, multi: bool) {
        if self.dialog_open {
            return;
        }
        self.dialog_open = true;
        let mut d = rfd::AsyncFileDialog::new().set_title(title);
        if let Some(s) = start {
            d = d.set_directory(s);
        }
        let tx = self.tx.clone();
        let ctx = ctx.clone();
        let fut: std::pin::Pin<Box<dyn std::future::Future<Output = Vec<PathBuf>> + Send>> = if multi {
            let f = d.pick_folders();
            Box::pin(async move { f.await.unwrap_or_default().into_iter().map(|h| h.path().to_path_buf()).collect() })
        } else {
            let f = d.pick_folder();
            Box::pin(async move { f.await.map(|h| vec![h.path().to_path_buf()]).unwrap_or_default() })
        };
        std::thread::spawn(move || {
            let picked = pollster::block_on(fut);
            let _ = tx.send(Msg::Picked(purpose, picked));
            ctx.request_repaint();
        });
    }

    /// Asks GitHub for a newer release in the background.
    /// An automatic check stays silent unless it finds one.
    fn start_update_check(&mut self, manual: bool) {
        if matches!(self.upd, Upd::Checking) {
            return;
        }
        self.upd = Upd::Checking;
        let tx = self.tx.clone();
        std::thread::spawn(move || {
            let _ = tx.send(Msg::Update(update::check(), manual));
        });
    }

    /// Step 1: the folder with the assemblies. Lists every assembly in it.
    fn set_project(&mut self, project: Option<PathBuf>) {
        save_setting("project_folder.txt", &project.as_ref().map(|p| p.to_string_lossy().to_string()).unwrap_or_default());
        self.project = project.clone();
        self.update_roots();
        self.pick.clear();
        self.auto_pick = true;
        self.rest.clear();
        self.expanded = None;
        self.result = None;
        self.packed = false;
        self.assemblies.clear();
        self.part_count = 0;
        let Some(project) = project else {
            self.listing = false;
            return;
        };
        self.recent.retain(|p| p != &project);
        self.recent.insert(0, project.clone());
        self.recent.truncate(6);
        save_setting("recent_folders.txt", &self.recent.iter().map(|p| p.to_string_lossy().to_string()).collect::<Vec<_>>().join("\n"));
        self.listing = true;
        let tx = self.tx.clone();
        std::thread::spawn(move || {
            let roots = vec![project];
            let mut parts = 0;
            let mut list = Vec::new();
            for root in &roots {
                let skip = root.join(pack::EXPORT_DIR);
                for e in walkdir::WalkDir::new(root)
                    .into_iter()
                    .filter_entry(|e| e.path() != skip && !(e.depth() > 0 && e.file_name().to_string_lossy().starts_with('.')))
                    .filter_map(Result::ok)
                    .filter(|e| e.file_type().is_file())
                {
                    let n = e.file_name().to_string_lossy().to_string();
                    let l = n.to_lowercase();
                    if l.starts_with("~$") {
                        continue;
                    }
                    if l.ends_with(".sldprt") {
                        parts += 1;
                    } else if l.ends_with(".sldasm") {
                        let dir = e.path().parent().map(|d| pack::rel_to(&roots, d)).unwrap_or_default();
                        list.push(Asm {
                            path: e.path().to_path_buf(),
                            name: n.rsplit_once('.').map(|x| x.0.to_string()).unwrap_or(n.clone()),
                            dir,
                        });
                    }
                }
            }
            list.sort_by_key(|a| (a.dir.to_lowercase(), a.name.to_lowercase()));
            let _ = tx.send(Msg::Listing { assemblies: list, parts });
        });
    }

    /// Step 3: extra folders to look in for parts. Checks again when the
    /// check page is showing.
    fn set_extra(&mut self, extra: Vec<PathBuf>) {
        let mut seen = HashSet::new();
        self.extra = extra.into_iter().filter(|p| seen.insert(p.clone())).collect();
        save_setting("extra_folders.txt", &self.extra.iter().map(|p| p.to_string_lossy().to_string()).collect::<Vec<_>>().join("\n"));
        self.update_roots();
        if self.stage == Stage::Check {
            self.start_check();
        }
    }

    fn update_roots(&mut self) {
        let all: Vec<PathBuf> = self.project.iter().chain(self.extra.iter()).cloned().collect();
        self.roots = resolve::top_folders(&all);
    }

    /// Where zips go by default: the export folder in the project folder.
    fn default_dest(&self) -> PathBuf {
        pack::default_dest(&self.project.iter().cloned().collect::<Vec<_>>())
    }

    /// Every assembly in the folder: all of them are checked.
    fn selection(&self) -> Vec<PathBuf> {
        self.assemblies.iter().map(|a| a.path.clone()).collect()
    }

    /// Puts the assemblies set aside while packing back with the others,
    /// for going back from the Done page to step 3 or 4.
    fn unsplit(&mut self) {
        let Some(res) = self.result.as_mut() else { return };
        if self.rest.is_empty() {
            return;
        }
        res.reports.append(&mut self.rest);
        for r in res.reports.iter_mut() {
            r.zip_path = PathBuf::new();
        }
        res.reports.sort_by_key(|r| r.top.to_string_lossy().to_lowercase());
    }

    fn start_check(&mut self) {
        let roots = self.roots.clone();
        let format = self.format;
        let tops = self.selection();
        if tops.is_empty() {
            return;
        }
        let top_only = false;
        self.stage = Stage::Checking;
        self.result = None;
        self.packed = false;
        self.expanded = None;
        self.show = Show::All;
        self.error = None;
        self.log.clear();
        self.progress = Progress::new(tops.len(), 0);
        let tx = self.tx.clone();
        std::thread::spawn(move || {
            let tx2 = tx.clone();
            let res = pack::check(&roots, &tops, top_only, format, &mut |e| {
                let _ = tx2.send(Msg::Ev(e));
            });
            let unix = |p: &Path| std::fs::metadata(p).and_then(|m| m.modified()).ok().and_then(|t| t.duration_since(SystemTime::UNIX_EPOCH).ok()).map(|d| d.as_secs() as i64).unwrap_or(0);
            let newest = res.reports.iter().map(|r| (r.top.clone(), r.included.iter().map(|f| unix(f)).max().unwrap_or(0))).collect();
            let _ = tx.send(Msg::Checked(res, newest));
        });
    }

    /// A new zip format on the Pack page. The format decides what the check
    /// looks for (name clashes in a flat zip, drawings for Pack and Go), so
    /// check again, keep the zip names and come back to the Pack page.
    fn change_format(&mut self, f: pack::Format) {
        self.format = f;
        save_setting("format.txt", if f == pack::Format::PackAndGo { "pack_and_go" } else { "onshape" });
        if let Some(res) = &self.result {
            self.keep_names = res.reports.iter().map(|r| (r.top.clone(), r.zip_stem.clone())).collect();
            self.back_to_review = true;
            self.start_check();
        }
    }

    fn to_pack(&self) -> Vec<&Report> {
        match &self.result {
            Some(r) => r.reports.iter().filter(|r| self.pick.contains(&r.top)).collect(),
            None => Vec::new(),
        }
    }

    fn start_pack(&mut self) {
        let Some(mut res) = self.result.take() else { return };
        // Only the ticked assemblies go into this run and its report.
        let (picked, rest): (Vec<Report>, Vec<Report>) = std::mem::take(&mut res.reports).into_iter().partition(|r| self.pick.contains(&r.top));
        res.reports = picked;
        self.rest = rest;
        let roots = self.roots.clone();
        let format = self.format;
        let total_bytes: u64 = res.reports.iter().map(|r| r.bytes).sum();
        let total = res.reports.len();
        self.progress = Progress::new(total, total_bytes);
        self.stage = Stage::Packing;
        self.error = None;
        self.stop = Arc::new(AtomicBool::new(false));
        let stop = self.stop.clone();
        let dest = self.dest.clone();
        let only_complete = false;
        let tx = self.tx.clone();
        let lang = i18n::current();
        let project = self.project.clone();
        let extra = self.extra.clone();
        std::thread::spawn(move || {
            let tx2 = tx.clone();
            let r = pack::write(&roots, &mut res, dest.as_deref(), only_complete, format, &stop, &mut |e| {
                let _ = tx2.send(Msg::Ev(e));
            });
            if r.is_ok() {
                // The report is written in the app's language; this thread has its own.
                i18n::set(&lang);
                let cx = pdfreport::Context { roots: &roots, project: project.as_deref(), extra: &extra, format, lang: lang.clone() };
                match pdfreport::write(&cx, &res) {
                    Ok(p) => res.pdf = Some(p),
                    Err(e) => res.pdf_error = Some(e),
                }
            }
            let _ = tx.send(Msg::Packed(res, r.err().map(|e| e.to_string())));
        });
    }

    /// Starts loading the pictures asked for. Pictures of missing files are
    /// drawn from the assembly that stores them, one thread per assembly.
    fn want_previews(&mut self, wanted: Vec<PathBuf>) {
        let mut by_parent: HashMap<PathBuf, Vec<(PathBuf, String)>> = HashMap::new();
        for w in wanted {
            match split_missing_key(&w) {
                Some((parent, saved)) => {
                    if self.previews.contains_key(&w) || self.preview_pending.contains(&w) {
                        continue;
                    }
                    self.preview_pending.insert(w.clone());
                    by_parent.entry(parent).or_default().push((w, saved));
                }
                None => self.want_preview(&w),
            }
        }
        for (parent, items) in by_parent {
            let tx = self.tx.clone();
            std::thread::spawn(move || {
                let bytes = std::fs::read(&parent).unwrap_or_default();
                let tree = crate::model::Tree::from_file(&bytes);
                let gfx = crate::model::Graphics::from_file(&bytes);
                drop(bytes);
                for (key, saved) in items {
                    let img = match (&tree, &gfx) {
                        (Some(tr), Some(g)) => g.mesh(tr, &saved).map(|m| {
                            let (w, h) = (400, 300);
                            ColorImage::from_rgba_unmultiplied([w, h], &crate::model::render(&m, w, h))
                        }),
                        _ => None,
                    };
                    if tx.send(Msg::Preview(key, img)).is_err() {
                        return;
                    }
                }
            });
        }
    }

    fn want_preview(&mut self, p: &Path) {
        if self.previews.contains_key(p) || self.preview_pending.contains(p) {
            return;
        }
        self.preview_pending.insert(p.to_path_buf());
        let tx = self.tx.clone();
        let p = p.to_path_buf();
        std::thread::spawn(move || {
            let img = std::fs::read(&p).ok().and_then(|b| swfile::preview_png(&b)).and_then(|png| {
                let i = image::load_from_memory_with_format(&png, image::ImageFormat::Png).ok()?.to_rgba8();
                let size = [i.width() as usize, i.height() as usize];
                Some(ColorImage::from_rgba_unmultiplied(size, i.as_raw()))
            });
            let _ = tx.send(Msg::Preview(p, img));
        });
    }

    fn poll(&mut self, ctx: &egui::Context) {
        while let Ok(m) = self.rx.try_recv() {
            match m {
                Msg::Listing { assemblies, parts } => {
                    self.assemblies = assemblies;
                    self.part_count = parts;
                    self.listing = false;
                }
                Msg::Ev(Event::Log(l)) => {
                    self.log.push(l);
                    if self.log.len() > 3000 {
                        self.log.drain(..1000);
                    }
                }
                Msg::Ev(Event::Assembly { n, total, name }) => {
                    let p = &mut self.progress;
                    if self.stage == Stage::Packing && p.n > 0 {
                        p.finished.push((p.name.clone(), p.file_total, p.zip_bytes));
                        p.done_bytes += p.zip_bytes;
                    }
                    p.n = n;
                    p.total = total;
                    p.name = name;
                    p.file_n = 0;
                    p.file_total = 0;
                    p.zip_bytes = 0;
                }
                Msg::Ev(Event::File { n, total, name, from, bytes }) => {
                    let p = &mut self.progress;
                    p.file_n = n;
                    p.file_total = total;
                    p.file_name = name;
                    p.file_from = from;
                    p.zip_bytes = bytes;
                }
                Msg::Checked(mut res, newest) => {
                    for r in res.reports.iter_mut() {
                        if let Some(n) = self.keep_names.get(&r.top) {
                            r.zip_stem = n.clone();
                        }
                    }
                    self.keep_names.clear();
                    self.newest = newest;
                    self.is_sub = res.reports.iter().flat_map(|r| r.included.iter().skip(1).filter(|p| is_asm(p)).cloned()).collect();
                    if std::mem::take(&mut self.auto_pick) {
                        self.pick = res.reports.iter().filter(|r| r.is_clean() && !self.is_sub.contains(&r.top)).map(|r| r.top.clone()).collect();
                    } else {
                        let have: HashSet<&PathBuf> = res.reports.iter().map(|r| &r.top).collect();
                        self.pick.retain(|p| have.contains(p));
                    }
                    self.rest.clear();
                    self.result = Some(res);
                    self.stage = if std::mem::take(&mut self.back_to_review) { Stage::Review } else { Stage::Check };
                }
                Msg::Packed(res, err) => {
                    self.packed = true;
                    let now = unix_now() as i64;
                    for r in res.reports.iter().filter(|r| !r.zip_path.as_os_str().is_empty()) {
                        self.history.insert(r.top.clone(), now);
                    }
                    save_history(&self.history);
                    self.result = Some(res);
                    self.error = err;
                    self.stage = Stage::Done;
                }
                Msg::Preview(p, img) => {
                    self.preview_pending.remove(&p);
                    let tex = img.map(|i| ctx.load_texture(p.to_string_lossy(), i, egui::TextureOptions::LINEAR));
                    self.previews.insert(p, tex);
                }
                Msg::Picked(purpose, picked) => {
                    self.dialog_open = false;
                    if picked.is_empty() {
                        continue;
                    }
                    match purpose {
                        PickFor::Project => self.set_project(picked.into_iter().next()),
                        PickFor::Extra => {
                            let mut e = self.extra.clone();
                            e.extend(picked);
                            self.set_extra(e);
                        }
                        PickFor::Dest => {
                            save_setting("destination.txt", &picked[0].to_string_lossy());
                            self.dest = Some(picked[0].clone());
                        }
                    }
                }
                Msg::Update(res, manual) => {
                    if res.is_ok() {
                        save_setting("last_update_check.txt", &unix_now().to_string());
                    }
                    self.upd = match res {
                        Ok(Some(rel)) => {
                            let skipped = load_setting("skipped_version.txt").as_deref() == Some(rel.version.as_str());
                            self.upd_banner = manual || !skipped;
                            Upd::Available(rel)
                        }
                        Ok(None) => Upd::Latest,
                        Err(e) => {
                            eprintln!("update check: {e}");
                            Upd::Failed
                        }
                    };
                }
            }
        }
    }
}

// ---------------------------------------------------------------- widgets

#[derive(Clone, Copy, PartialEq)]
enum Kind {
    Primary,
    Secondary,
    Tertiary,
    Ghost,
}

/// A flat, square button, text left-aligned, as tall as `h`.
fn button(ui: &mut egui::Ui, text: &str, kind: Kind, width: f32, h: f32, enabled: bool) -> egui::Response {
    let width = width.max(ui.painter().layout_no_wrap(text.to_string(), sans(14.0), Color32::WHITE).size().x + 48.0);
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(width, h), if enabled { Sense::click() } else { Sense::hover() });
    let hover = enabled && resp.hovered();
    let (fill, fg, stroke) = match (kind, enabled) {
        (_, false) if kind == Kind::Ghost || kind == Kind::Tertiary => (Color32::TRANSPARENT, pal().TEXT_OFF, if kind == Kind::Tertiary { Some(pal().DISABLED) } else { None }),
        (_, false) => (pal().DISABLED, pal().TEXT_OFF, None),
        (Kind::Primary, _) => (if hover { pal().BLUE_HOVER } else { pal().BLUE }, Color32::WHITE, None),
        (Kind::Secondary, _) => (if hover { pal().SECONDARY_HOVER } else { pal().SECONDARY }, Color32::WHITE, None),
        (Kind::Tertiary, _) => (if hover { pal().BLUE_HOVER } else { Color32::TRANSPARENT }, if hover { Color32::WHITE } else { pal().LINK }, Some(if hover { pal().BLUE_HOVER } else { pal().LINK })),
        (Kind::Ghost, _) => (if hover { pal().LAYER_HOVER } else { Color32::TRANSPARENT }, pal().LINK, None),
    };
    let p = ui.painter();
    p.rect_filled(rect, CornerRadius::ZERO, fill);
    if let Some(s) = stroke {
        p.rect_stroke(rect, CornerRadius::ZERO, Stroke::new(1.0, s), StrokeKind::Inside);
    }
    p.text(Pos2::new(rect.left() + 16.0, rect.center().y), Align2::LEFT_CENTER, text, sans(14.0), fg);
    if resp.has_focus() {
        p.rect_stroke(rect.shrink(2.0), CornerRadius::ZERO, Stroke::new(2.0, Color32::WHITE), StrokeKind::Inside);
        p.rect_stroke(rect, CornerRadius::ZERO, Stroke::new(2.0, pal().BLUE), StrokeKind::Inside);
    }
    if enabled {
        resp.on_hover_cursor(egui::CursorIcon::PointingHand)
    } else {
        resp
    }
}

fn paint_tag(p: &egui::Painter, left_center: Pos2, text: &str, c: (Color32, Color32)) {
    let g = p.layout_no_wrap(text.to_string(), sans(12.0), c.1);
    let rect = Rect::from_min_size(Pos2::new(left_center.x, left_center.y - 12.0), Vec2::new(g.size().x + 16.0, 24.0));
    p.rect_filled(rect, CornerRadius::same(12), c.0);
    p.galley(Pos2::new(rect.left() + 8.0, rect.center().y - g.size().y / 2.0), g, c.1);
}

/// Single line, cut with … at `width`.
fn paint_text(p: &egui::Painter, pos: Pos2, align: Align2, text: &str, font: FontId, color: Color32, width: f32) {
    let mut job = LayoutJob::simple_singleline(text.to_string(), font, color);
    job.wrap = egui::text::TextWrapping::truncate_at_width(width.max(10.0));
    let g = p.layout_job(job);
    let r = align.anchor_size(pos, g.size());
    p.galley(r.min, g, color);
}

fn label(ui: &mut egui::Ui, text: &str) {
    ui.label(rt(text, sans(12.0), pal().TEXT2));
}

/// The title of a page (28 light) and one line on what to do now.
fn page_title(ui: &mut egui::Ui, title: &str, sub: &str) {
    ui.spacing_mut().item_spacing.y = 0.0;
    ui.label(rt(title, light(28.0), pal().TEXT));
    ui.add_space(8.0);
    ui.label(rt(sub, sans(14.0), pal().TEXT2));
    ui.add_space(32.0);
}

/// A section heading (16 semibold) with an optional helper line, and
/// something on the right such as a button or filter chips.
fn section(ui: &mut egui::Ui, title: &str, helper: &str, right: impl FnOnce(&mut egui::Ui)) {
    ui.horizontal(|ui| {
        ui.vertical(|ui| {
            ui.spacing_mut().item_spacing.y = 4.0;
            ui.label(rt(title, semi(16.0), pal().TEXT));
            if !helper.is_empty() {
                ui.label(rt(helper, sans(12.0), pal().TEXT2));
            }
        });
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Max), right);
    });
    ui.add_space(8.0);
}

/// Space between two sections of a page.
const SECTION_GAP: f32 = 32.0;

fn checkbox(ui: &mut egui::Ui, on: &mut bool, text: &str) -> egui::Response {
    ui.checkbox(on, rt(text, sans(14.0), pal().TEXT))
}

fn progress_bar(ui: &mut egui::Ui, frac: f32, h: f32, color: Color32) {
    let (rect, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), h), Sense::hover());
    ui.painter().rect_filled(rect, CornerRadius::ZERO, pal().BORDER);
    let mut r = rect;
    r.set_width(rect.width() * frac.clamp(0.0, 1.0));
    ui.painter().rect_filled(r, CornerRadius::ZERO, color);
}

fn icon_check(p: &egui::Painter, c: Pos2, r: f32, fill: Color32) {
    p.circle_filled(c, r, fill);
    let s = r / 7.0;
    p.line_segment([Pos2::new(c.x - 3.2 * s, c.y + 0.2 * s), Pos2::new(c.x - 1.1 * s, c.y + 2.3 * s)], Stroke::new(1.6, Color32::WHITE));
    p.line_segment([Pos2::new(c.x - 1.1 * s, c.y + 2.3 * s), Pos2::new(c.x + 3.4 * s, c.y - 2.5 * s)], Stroke::new(1.6, Color32::WHITE));
}

fn icon_warn(p: &egui::Painter, c: Pos2, r: f32) {
    p.circle_filled(c, r, pal().RED);
    p.line_segment([Pos2::new(c.x, c.y - r * 0.45), Pos2::new(c.x, c.y + r * 0.1)], Stroke::new(1.8, Color32::WHITE));
    p.circle_filled(Pos2::new(c.x, c.y + r * 0.45), 1.2, Color32::WHITE);
}


pub(crate) fn fmt_bytes(b: u64) -> String {
    let mb = b as f64 / 1_048_576.0;
    let s = if b < 1_048_576 {
        format!("{} KB", b.div_ceil(1024))
    } else if mb >= 1000.0 {
        format!("{:.1} GB", mb / 1024.0)
    } else if mb >= 10.0 {
        format!("{mb:.0} MB")
    } else {
        format!("{mb:.1} MB")
    };
    // Swedish and German write 1,4 MB.
    let dec = t("num.decimal");
    if dec == "." { s } else { s.replace('.', &dec) }
}


/// A length in mm for people: "450 mm", "6,5 m".
pub(crate) fn fmt_len(mm: f32) -> String {
    let s = if mm >= 1000.0 { format!("{:.1} m", mm / 1000.0) } else if mm < 10.0 { format!("{mm:.1} mm") } else { format!("{mm:.0} mm") };
    let dec = t("num.decimal");
    if dec == "." { s } else { s.replace('.', &dec) }
}

/// Outer size: "102 × 172 × 57 mm".
pub(crate) fn fmt_dims(d: [f32; 3]) -> String {
    let one = |v: f32| if v < 10.0 { format!("{v:.1}") } else { format!("{v:.0}") };
    let s = format!("{} × {} × {} mm", one(d[0]), one(d[1]), one(d[2]));
    let dec = t("num.decimal");
    if dec == "." { s } else { s.replace('.', &dec) }
}

fn fmt_secs(s: f64) -> String {
    let s = s.max(0.0) as u64;
    if s >= 60 {
        tf("time.min_s", &[("m", &(s / 60)), ("s", &(s % 60))])
    } else {
        tf("time.s", &[("s", &s)])
    }
}


// ---------------------------------------------------------------- frame

impl eframe::App for App {
    fn ui(&mut self, root_ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = root_ui.ctx().clone();
        self.poll(&ctx);
        if matches!(self.stage, Stage::Checking | Stage::Packing) || self.listing || !self.preview_pending.is_empty() || matches!(self.upd, Upd::Checking) {
            ctx.request_repaint_after(std::time::Duration::from_millis(60));
        }

        self.header(root_ui);
        if self.stage != Stage::Welcome {
            self.steps(root_ui);
        }
        self.update_banner(root_ui);
        self.footer(root_ui);

        egui::CentralPanel::default()
            .frame(egui::Frame::new().fill(pal().BG).inner_margin(Margin { left: PAD_X, right: PAD_X, top: 24, bottom: 16 }))
            .show(root_ui, |ui| match self.stage {
                Stage::Welcome => self.welcome(ui),
                Stage::Select => self.select(ui),
                Stage::Checking => self.checking(ui),
                Stage::Check => self.check(ui),
                Stage::Review => self.review(ui),
                Stage::Packing => self.packing(ui),
                Stage::Done => self.done(ui),
            });
        self.big_preview_modal(root_ui.ctx());
    }
}

impl App {
    fn header(&mut self, root: &mut egui::Ui) {
        egui::Panel::top("header")
            .exact_size(48.0)
            .frame(egui::Frame::new().fill(pal().HEADER).inner_margin(Margin::symmetric(16, 0)).stroke(Stroke::new(1.0, Color32::from_rgb(0x39, 0x39, 0x39))))
            .show(root, |ui| {
                ui.horizontal_centered(|ui| {
                    ui.label(rt("SW Pack", semi(14.0), Color32::WHITE));
                    ui.add_space(4.0);
                    ui.label(rt(t("app.tagline"), sans(14.0), Color32::from_rgb(0xc6, 0xc6, 0xc6)));
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        self.version_menu(ui);
                        ui.add_space(8.0);
                        let busy = matches!(self.stage, Stage::Checking | Stage::Packing);
                        if self.stage != Stage::Welcome && !busy {
                            let r = ui.add(egui::Label::new(rt(t("header.about"), sans(14.0), Color32::from_rgb(0xc6, 0xc6, 0xc6))).sense(Sense::click()));
                            if r.on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
                                self.show_welcome_again = true;
                                self.stage = Stage::Welcome;
                            }
                            ui.add_space(8.0);
                        }
                        self.header_settings(ui);
                    });
                });
            });
    }

    /// The version number in the header, opening the update settings.
    fn version_menu(&mut self, ui: &mut egui::Ui) {
        let available = matches!(self.upd, Upd::Available(_));
        let label = if available { format!("v{} \u{2022}", env!("CARGO_PKG_VERSION")) } else { format!("v{}", env!("CARGO_PKG_VERSION")) };
        let color = if available { Color32::from_rgb(0x78, 0xa9, 0xff) } else { Color32::from_rgb(0x8d, 0x8d, 0x8d) };
        ui.scope(|ui| {
            header_menu_style(ui);
            let r = ui.menu_button(rt(label, mono(12.0), color), |ui| {
                ui.set_min_width(300.0);
                ui.spacing_mut().item_spacing.y = 8.0;
                ui.label(rt(tf("update.this_version", &[("version", &env!("CARGO_PKG_VERSION"))]), semi(14.0), pal().TEXT));
                let (status, col) = match &self.upd {
                    Upd::Idle => (String::new(), pal().TEXT2),
                    Upd::Checking => (t("update.checking"), pal().TEXT2),
                    Upd::Latest => (t("update.latest"), pal().TEXT2),
                    Upd::Failed => (t("update.failed"), pal().RED),
                    Upd::Available(r) => (tf("update.available", &[("version", &r.version)]), pal().LINK),
                };
                if !status.is_empty() {
                    ui.add(egui::Label::new(rt(status, sans(13.0), col)).wrap());
                }
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 1.0;
                    if let Upd::Available(_) = self.upd {
                        if button(ui, &t("update.show"), Kind::Primary, 0.0, 32.0, true).clicked() {
                            self.upd_banner = true;
                            ui.close();
                        }
                    }
                    let checking = matches!(self.upd, Upd::Checking);
                    if button(ui, &t("update.check_now"), Kind::Tertiary, 0.0, 32.0, !checking).clicked() {
                        self.start_update_check(true);
                    }
                });
                let mut auto = self.upd_auto;
                checkbox(ui, &mut auto, &t("update.auto"));
                if auto != self.upd_auto {
                    self.upd_auto = auto;
                    save_setting("update_check.txt", if auto { "on" } else { "off" });
                }
                ui.add(egui::Label::new(rt(t("update.privacy"), sans(12.0), pal().TEXT2)).wrap());
            });
            r.response.on_hover_text(t("update.menu_tip"));
        });
    }

    /// A bar under the steps when a newer release is out.
    fn update_banner(&mut self, root: &mut egui::Ui) {
        let rel = match &self.upd {
            Upd::Available(r) if self.upd_banner => r.clone(),
            _ => return,
        };
        egui::Panel::top("update")
            .frame(egui::Frame::new().fill(pal().BG).inner_margin(Margin { left: PAD_X, right: PAD_X, top: 12, bottom: 0 }))
            .show(root, |ui| {
                notification(ui, pal().BLUE, &tf("update.title", &[("version", &rel.version)]), |ui| {
                    ui.label(rt(tf("update.body", &[("current", &env!("CARGO_PKG_VERSION"))]), sans(14.0), pal().TEXT));
                    ui.spacing_mut().item_spacing.y = 2.0;
                    for (heading, line) in update::short_notes(&rel.notes, 6) {
                        let font = if heading { semi(12.0) } else { sans(12.0) };
                        ui.add(egui::Label::new(rt(line, font, pal().TEXT2)).wrap());
                    }
                    ui.add_space(6.0);
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = 1.0;
                        let dl = rel.download.clone().unwrap_or_else(|| rel.page.clone());
                        if button(ui, &t("update.download"), Kind::Primary, 0.0, 32.0, true).on_hover_text(dl.rsplit('/').next().unwrap_or_default()).clicked() {
                            open_url(&dl);
                        }
                        if button(ui, &t("update.notes"), Kind::Ghost, 0.0, 32.0, true).clicked() {
                            open_url(&rel.page);
                        }
                        if button(ui, &t("update.later"), Kind::Ghost, 0.0, 32.0, true).clicked() {
                            self.upd_banner = false;
                        }
                        if button(ui, &t("update.skip"), Kind::Ghost, 0.0, 32.0, true).clicked() {
                            save_setting("skipped_version.txt", &rel.version);
                            self.upd_banner = false;
                        }
                    });
                });
            });
    }

    /// Theme switch and language menu, on the dark header bar.
    fn header_settings(&mut self, ui: &mut egui::Ui) {
        let fg = Color32::from_rgb(0xc6, 0xc6, 0xc6);
        let hover_bg = Color32::from_rgb(0x33, 0x33, 0x33);
        let dark = DARK_ON.load(Ordering::Relaxed);

        // language menu
        let cur = i18n::current();
        let langs = i18n::languages();
        let name = langs.iter().find(|l| l.0 == cur).map(|l| l.1.clone()).unwrap_or_default();
        ui.scope(|ui| {
            header_menu_style(ui);
            let r = ui.menu_button(rt(name, sans(14.0), fg), |ui| {
                ui.set_min_width(160.0);
                for (code, lname) in &langs {
                    if ui.selectable_label(*code == cur, rt(lname, sans(14.0), pal().TEXT)).clicked() {
                        i18n::set(code);
                        save_setting("language.txt", code);
                        ui.close();
                    }
                }
            });
            r.response.on_hover_text(t("header.language"));
        });

        // light / dark switch
        let (rect, resp) = ui.allocate_exact_size(Vec2::splat(48.0), Sense::click());
        let p = ui.painter();
        if resp.hovered() {
            p.rect_filled(rect, CornerRadius::ZERO, hover_bg);
        }
        let ctr = rect.center();
        if dark {
            // sun: click for light
            p.circle_filled(ctr, 4.5, fg);
            for i in 0..8 {
                let a = i as f32 * std::f32::consts::FRAC_PI_4;
                let d = Vec2::new(a.cos(), a.sin());
                p.line_segment([ctr + d * 7.0, ctr + d * 9.5], Stroke::new(1.5, fg));
            }
        } else {
            // moon: click for dark
            p.circle_filled(ctr, 7.5, fg);
            p.circle_filled(ctr + Vec2::new(4.0, -3.0), 6.5, pal().HEADER);
            if resp.hovered() {
                p.circle_filled(ctr + Vec2::new(4.0, -3.0), 6.5, hover_bg);
            }
        }
        let tip = if dark { t("header.to_light") } else { t("header.to_dark") };
        if resp.on_hover_text(tip).on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
            set_dark(ui.ctx(), !dark);
            save_setting("theme.txt", if dark { "light" } else { "dark" });
        }
    }

    fn steps(&mut self, root: &mut egui::Ui) {
        let active = match self.stage {
            Stage::Welcome | Stage::Select => 1,
            Stage::Checking => 2,
            Stage::Check => 3,
            Stage::Review | Stage::Packing => 4,
            Stage::Done => 6,
        };
        let busy = matches!(self.stage, Stage::Checking | Stage::Packing);
        let has_check = self.result.is_some() && !busy;
        let can_check = !busy && (has_check || (!self.selection().is_empty() && !self.listing));
        // Which steps can be opened by clicking them.
        let reachable = [!busy, can_check, can_check, has_check, self.packed && !busy];
        let mut go: Option<usize> = None;
        egui::Panel::top("steps")
            .exact_size(72.0)
            .frame(egui::Frame::new().fill(pal().LAYER).inner_margin(Margin { left: PAD_X, right: PAD_X, top: 14, bottom: 10 }))
            .show(root, |ui| {
                let names: Vec<(String, String)> = ["select", "check", "find", "pack", "done"].iter().map(|k| (t(&format!("steps.{k}")), t(&format!("steps.{k}.sub")))).collect();
                let n = names.len() as f32;
                let w = (ui.available_width() - (n - 1.0) * 16.0) / n;
                let top = ui.max_rect().top();
                for (i, (name, d)) in names.iter().enumerate() {
                    let i = i + 1;
                    let x = ui.max_rect().left() + (i - 1) as f32 * (w + 16.0);
                    let area = Rect::from_min_size(Pos2::new(x, top), Vec2::new(w, 48.0));
                    let clickable = reachable[i - 1] && i != active;
                    let resp = ui.interact(area, ui.make_persistent_id(("step", i)), if clickable { Sense::click() } else { Sense::hover() });
                    let p = ui.painter();
                    if clickable && resp.hovered() {
                        p.rect_filled(area, CornerRadius::ZERO, pal().LAYER_HOVER);
                    }
                    let (line, tc, font) = if i < active {
                        (pal().BLUE, pal().TEXT, sans(14.0))
                    } else if i == active {
                        (pal().BLUE, pal().TEXT, semi(14.0))
                    } else {
                        (pal().BORDER_STRONG, pal().TEXT2, sans(14.0))
                    };
                    p.line_segment([Pos2::new(x, top), Pos2::new(x + w, top)], Stroke::new(2.0, line));
                    let c = Pos2::new(x + 8.0, top + 18.0);
                    if i < active {
                        icon_check(p, c, 7.0, pal().BLUE);
                    } else if i == active {
                        p.circle_stroke(c, 7.0, Stroke::new(1.5, pal().BLUE));
                        p.circle_filled(c, 3.5, pal().BLUE);
                    } else {
                        p.circle_stroke(c, 7.0, Stroke::new(1.0, pal().TEXT2));
                    }
                    p.text(Pos2::new(x + 24.0, top + 10.0), Align2::LEFT_TOP, format!("{i}. {name}"), font, if clickable && resp.hovered() { pal().LINK } else { tc });
                    p.text(Pos2::new(x + 24.0, top + 30.0), Align2::LEFT_TOP, d, sans(12.0), pal().TEXT2);
                    if clickable && resp.on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
                        go = Some(i);
                    }
                }
            });
        if matches!(go, Some(2..=4)) {
            self.unsplit();
        }
        match go {
            Some(1) => self.stage = Stage::Select,
            // From step 1 the selection may have changed, so check again.
            Some(2) | Some(3) if self.result.is_some() && self.stage != Stage::Select => self.stage = Stage::Check,
            Some(2) | Some(3) => self.start_check(),
            Some(4) => self.stage = Stage::Review,
            Some(5) => self.stage = Stage::Done,
            _ => {}
        }
    }

    fn footer(&mut self, root: &mut egui::Ui) {
        egui::Panel::bottom("footer")
            .exact_size(64.0)
            .frame(egui::Frame::new().fill(pal().LAYER).inner_margin(Margin { left: PAD_X, right: 0, top: 0, bottom: 0 }).stroke(Stroke::new(1.0, pal().BORDER)))
            .show(root, |ui| {
                ui.horizontal_centered(|ui| {
                    ui.spacing_mut().item_spacing.x = 1.0;
                    match self.stage {
                        Stage::Welcome => self.footer_welcome(ui),
                        Stage::Select => self.footer_select(ui),
                        Stage::Checking => {
                            ui.label(rt(t("checking.footer"), sans(14.0), pal().TEXT2));
                        }
                        Stage::Check => self.footer_check(ui),
                        Stage::Review => self.footer_review(ui),
                        Stage::Packing => self.footer_packing(ui),
                        Stage::Done => self.footer_done(ui),
                    }
                });
            });
    }

    // ------------------------------------------------------------ 0 welcome

    fn welcome(&mut self, ui: &mut egui::Ui) {
        egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
            ui.add_space(32.0);
            ui.spacing_mut().item_spacing.y = 8.0;
            ui.label(rt(t("welcome.kicker"), sans(14.0), pal().TEXT2));
            ui.scope(|ui| {
                ui.set_max_width(780.0);
                ui.label(rt(t("welcome.title"), light(40.0), pal().TEXT));
                ui.add_space(8.0);
                ui.label(rt(
                    t("welcome.body"),
                    sans(16.0),
                    pal().TEXT2,
                ));
            });
            ui.add_space(32.0);
            let steps: Vec<(String, String)> = (1..=5).map(|i| (t(&format!("welcome.{i}.title")), t(&format!("welcome.{i}.text")))).collect();
            let w = (ui.available_width() - 4.0 * 16.0) / 5.0;
            let galleys: Vec<_> = steps.iter().map(|(_, d)| ui.painter().layout(d.to_string(), sans(14.0), pal().TEXT2, w - 32.0)).collect();
            let h = 78.0 + galleys.iter().map(|g| g.size().y).fold(0.0, f32::max) + 24.0;
            ui.horizontal_top(|ui| {
                ui.spacing_mut().item_spacing.x = 16.0;
                for (i, ((title, _), g)) in steps.iter().zip(galleys).enumerate() {
                    let (rect, _) = ui.allocate_exact_size(Vec2::new(w, h), Sense::hover());
                    let p = ui.painter();
                    p.rect_filled(rect, CornerRadius::ZERO, pal().LAYER);
                    p.line_segment([rect.left_top(), rect.right_top()], Stroke::new(2.0, pal().BLUE));
                    p.text(rect.left_top() + Vec2::new(16.0, 18.0), Align2::LEFT_TOP, format!("0{}", i + 1), mono(12.0), pal().TEXT2);
                    p.text(rect.left_top() + Vec2::new(16.0, 40.0), Align2::LEFT_TOP, title, sans(20.0), pal().TEXT);
                    p.galley(rect.left_top() + Vec2::new(16.0, 78.0), g, pal().TEXT2);
                }
            });
        });
    }

    fn footer_welcome(&mut self, ui: &mut egui::Ui) {
        ui.label(rt(t("welcome.footer"), sans(14.0), pal().TEXT2));
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if button(ui, &t("welcome.start"), Kind::Primary, 220.0, 64.0, true).clicked() {
                save_setting("welcome_done.txt", "1");
                self.stage = if self.result.is_some() && self.show_welcome_again { Stage::Check } else { Stage::Select };
                if self.result.is_none() {
                    self.stage = Stage::Select;
                }
            }
        });
    }

    // ------------------------------------------------------------ 1 select

    fn select(&mut self, ui: &mut egui::Ui) {
        page_title(ui, &t("select.title"), &t("select.subtitle"));

        // The folder with the assemblies
        let helper = if self.listing {
            t("select.looking")
        } else if self.project.is_some() {
            format!("{} {}", t("select.folder_help"), tn("select.found", self.assemblies.len(), &[]))
        } else {
            t("select.folder_help")
        };
        section(ui, &t("select.root_label"), &helper, |_| {});
        let mut choose = false;
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 0.0;
            let w = ui.available_width() - 160.0;
            let (rect, resp) = ui.allocate_exact_size(Vec2::new(w, 40.0), Sense::click());
            ui.painter().rect_filled(rect, CornerRadius::ZERO, if resp.hovered() { pal().LAYER_HOVER } else { pal().LAYER });
            ui.painter().line_segment([rect.left_bottom(), rect.right_bottom()], Stroke::new(1.0, pal().BORDER_STRONG));
            let tp = Pos2::new(rect.left() + 16.0, rect.center().y);
            match &self.project {
                Some(r) => paint_text(ui.painter(), tp, Align2::LEFT_CENTER, &r.display().to_string(), sans(14.0), pal().TEXT, w - 32.0),
                None => paint_text(ui.painter(), tp, Align2::LEFT_CENTER, &t("select.no_folder"), sans(14.0), pal().TEXT_OFF, w - 32.0),
            }
            if resp.on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
                choose = true;
            }
            ui.add_space(16.0);
            let kind = if self.project.is_none() { Kind::Primary } else { Kind::Tertiary };
            if button(ui, &t("select.choose_folder"), kind, 144.0, 40.0, true).clicked() {
                choose = true;
            }
        });
        if choose {
            let start = self.project.clone();
            self.open_folder_dialog(&ui.ctx().clone(), PickFor::Project, t("select.root_dialog"), start, false);
        }
        ui.add_space(SECTION_GAP);
        let Some(root) = self.project.clone() else {
            ui.label(rt(t("select.start_hint"), sans(14.0), pal().TEXT2));
            return;
        };

        // Folders chosen before, to choose again with one click.
        let recent: Vec<PathBuf> = self.recent.iter().filter(|p| **p != root).cloned().collect();
        if !recent.is_empty() {
            section(ui, &t("select.recent"), &t("select.recent_help"), |_| {});
            let mut go: Option<PathBuf> = None;
            ui.vertical(|ui| {
                ui.spacing_mut().item_spacing.y = 0.0;
                for p in &recent {
                    let w = ui.available_width();
                    let (rect, resp) = ui.allocate_exact_size(Vec2::new(w, 48.0), Sense::click());
                    let pa = ui.painter();
                    pa.rect_filled(rect, CornerRadius::ZERO, if resp.hovered() { pal().LAYER_HOVER } else { pal().LAYER });
                    pa.line_segment([rect.left_bottom(), rect.right_bottom()], Stroke::new(1.0, pal().BORDER));
                    paint_text(pa, Pos2::new(rect.left() + 16.0, rect.center().y), Align2::LEFT_CENTER, &p.display().to_string(), sans(14.0), pal().TEXT, w - 120.0);
                    pa.text(Pos2::new(rect.right() - 16.0, rect.center().y), Align2::RIGHT_CENTER, t("select.recent_choose"), sans(14.0), if resp.hovered() { pal().TEXT } else { pal().LINK });
                    if resp.on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
                        go = Some(p.clone());
                    }
                }
            });
            if let Some(p) = go {
                self.set_project(Some(p));
            }
        }
    }

    fn footer_select(&mut self, ui: &mut egui::Ui) {
        let n = self.selection().len();
        let msg = match (self.project.is_some(), n) {
            (false, _) => t("select.footer.no_root"),
            (true, _) if self.listing => t("select.looking"),
            (true, 0) => t("select.footer.none"),
            (true, n) => tn("select.footer.n", n, &[]),
        };
        ui.label(rt(msg, sans(14.0), if n > 0 { pal().TEXT } else { pal().TEXT2 }));
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if button(ui, &t("select.check_button"), Kind::Primary, 220.0, 64.0, n > 0 && !self.listing).clicked() {
                self.start_check();
            }
        });
    }

    // ------------------------------------------------------------ 2 check

    fn checking(&mut self, ui: &mut egui::Ui) {
        ui.spacing_mut().item_spacing.y = 0.0;
        ui.label(rt(t("checking.title"), light(28.0), pal().TEXT));
        ui.add_space(4.0);
        ui.label(rt(t("checking.subtitle"), sans(14.0), pal().TEXT2));
        ui.add_space(24.0);
        let p = &self.progress;
        egui::Frame::new().fill(pal().LAYER).inner_margin(Margin::same(16)).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.spacing_mut().item_spacing.y = 8.0;
            ui.horizontal(|ui| {
                ui.label(rt(t("checking.assemblies"), sans(14.0), pal().TEXT));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.label(rt(if p.n == 0 { t("checking.searching") } else { tf("progress.of", &[("n", &p.n), ("total", &p.total)]) }, sans(14.0), pal().TEXT));
                });
            });
            progress_bar(ui, if p.total > 0 { p.n.saturating_sub(1) as f32 / p.total as f32 } else { 0.0 }, 8.0, pal().BLUE);
            ui.label(rt(if p.name.is_empty() { String::new() } else { tf("checking.reading", &[("name", &p.name)]) }, sans(12.0), pal().TEXT2));
        });
        ui.add_space(16.0);
        self.log_box(ui);
    }

    fn log_box(&self, ui: &mut egui::Ui) {
        egui::Frame::new().fill(pal().LAYER).inner_margin(Margin::same(16)).show(ui, |ui| {
            ui.set_width(ui.available_width());
            label(ui, &t("log.label"));
            egui::ScrollArea::vertical().id_salt("log").stick_to_bottom(true).auto_shrink([false, false]).max_height(ui.available_height() - 8.0).show(ui, |ui| {
                ui.spacing_mut().item_spacing.y = 2.0;
                let start = self.log.len().saturating_sub(400);
                for l in &self.log[start..] {
                    ui.label(rt(l, mono(12.0), pal().TEXT2));
                }
            });
        });
    }

    fn check(&mut self, ui: &mut egui::Ui) {
        // The whole page scrolls, so an open assembly's details get the full height.
        egui::ScrollArea::vertical().id_salt("checkpage").auto_shrink([false, false]).show(ui, |ui| {
            ui.set_width(ui.available_width() - 16.0);
            self.check_page(ui);
        });
    }

    fn check_page(&mut self, ui: &mut egui::Ui) {
        let Some(res) = &self.result else { return };
        let roots = self.roots.clone();
        let total = res.reports.len();
        let ok = res.ok_count();
        let bad = total - ok;
        // The title gives the result; the line under it says what to do.
        let title = if bad == 0 { tn("check.title_ok", total, &[]) } else { tf("check.title_missing", &[("bad", &bad), ("total", &total)]) };
        let mut sub = if bad == 0 { t("check.subtitle_ok") } else { t("check.subtitle_missing") };
        if !res.skipped_sub.is_empty() {
            sub = format!("{sub} {}", tn("check.skipped", res.skipped_sub.len(), &[]));
        }
        page_title(ui, &title, &sub);

        let hint = top_missing_folder(res);
        self.search_panel(ui, bad, hint);
        ui.add_space(SECTION_GAP);
        self.check_list(ui, &roots);
    }

    /// Does `r` pass every filter but the status chips?
    fn passes(&self, r: &Report, now: i64) -> bool {
        if self.tops_only && self.is_sub.contains(&r.top) {
            return false;
        }
        let newest = self.newest.get(&r.top).copied().unwrap_or(0);
        let packed = self.history.get(&r.top).copied();
        let ok = match self.f_packed {
            PackedF::All => true,
            PackedF::Never => packed.is_none(),
            PackedF::Before => packed.is_some(),
            PackedF::Changed => packed.is_some_and(|t| newest > t),
        };
        let day = 86_400;
        let age = now - newest;
        let ok = ok
            && match self.f_age {
                AgeF::Any => true,
                AgeF::Week => age <= 7 * day,
                AgeF::Month => age <= 30 * day,
                AgeF::Year => age <= 365 * day,
                AgeF::Older => age > 365 * day,
            };
        let mb = r.bytes as f64 / 1_048_576.0;
        let ok = ok
            && match self.f_size {
                SizeF::Any => true,
                SizeF::Small => mb < 10.0,
                SizeF::Medium => (10.0..100.0).contains(&mb),
                SizeF::Large => mb >= 100.0,
            };
        let f = self.search.trim().to_lowercase();
        ok && (f.is_empty() || r.top.to_string_lossy().to_lowercase().contains(&f))
    }

    fn status_of(r: &Report) -> Show {
        if !r.is_clean() {
            Show::Problems
        } else if !r.guessed.is_empty() {
            Show::Old
        } else {
            Show::Complete
        }
    }

    /// The filters, the list with a tick box per assembly, and the details of
    /// the one that is open.
    fn check_list(&mut self, ui: &mut egui::Ui, roots: &[PathBuf]) {
        let now = unix_now() as i64;
        section(ui, &t("check.list_title"), &t("check.list_help"), |_| {});

        // Filters: search, then drop-down lists.
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 16.0;
            ui.spacing_mut().interact_size.y = 40.0;
            ui.spacing_mut().button_padding = Vec2::new(12.0, 10.0);
            let combo_w = 170.0;
            let tops_w = 250.0;
            // The drop-downs grow with their text, so leave them some room.
            let search_w = (ui.available_width() - tops_w - 3.0 * combo_w - 4.0 * 16.0 - 40.0).max(160.0);
            ui.vertical(|ui| {
                ui.spacing_mut().item_spacing.y = 4.0;
                label(ui, &t("filter.search"));
                egui::Frame::new().fill(pal().LAYER).inner_margin(Margin::symmetric(12, 0)).show(ui, |ui| {
                    ui.add_sized(
                        [search_w - 24.0, 38.0],
                        egui::TextEdit::singleline(&mut self.search)
                            .hint_text(rt(t("select.search_hint"), sans(14.0), pal().TEXT_OFF))
                            .font(sans(14.0))
                            .frame(egui::Frame::NONE)
                            .align(Align2::LEFT_CENTER),
                    );
                });
            });
            let mut tops = self.tops_only;
            combo(ui, "f_tops", &t("filter.show"), tops_w, &mut tops, &[(true, t("filter.tops_only")), (false, t("filter.all_asm"))]);
            self.tops_only = tops;
            combo(ui, "f_packed", &t("filter.packed"), combo_w, &mut self.f_packed, &[(PackedF::All, t("filter.any")), (PackedF::Never, t("filter.never")), (PackedF::Before, t("filter.before")), (PackedF::Changed, t("filter.changed"))]);
            combo(ui, "f_age", &t("filter.age"), combo_w, &mut self.f_age, &[(AgeF::Any, t("filter.any_time")), (AgeF::Week, t("filter.week")), (AgeF::Month, t("filter.month")), (AgeF::Year, t("filter.year")), (AgeF::Older, t("filter.older"))]);
            combo(ui, "f_size", &t("filter.size"), combo_w, &mut self.f_size, &[(SizeF::Any, t("filter.any_size")), (SizeF::Small, t("filter.small")), (SizeF::Medium, t("filter.medium")), (SizeF::Large, t("filter.large"))]);
        });
        ui.add_space(12.0);

        let Some(res) = &self.result else { return };
        let base: Vec<usize> = (0..res.reports.len()).filter(|&i| self.passes(&res.reports[i], now)).collect();
        let count = |s: Show| base.iter().filter(|&&i| Self::status_of(&res.reports[i]) == s).count();
        let (n_ok, n_bad, n_old) = (count(Show::Complete), count(Show::Problems), count(Show::Old));
        let mut show = self.show;
        let mut clear = false;
        let filtered = show != Show::All || !self.tops_only || self.f_packed != PackedF::All || self.f_age != AgeF::Any || self.f_size != SizeF::Any || !self.search.is_empty();
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 8.0;
            let mut chips = vec![(Show::All, tf("filter.all", &[("n", &base.len())])), (Show::Complete, tf("filter.complete", &[("n", &n_ok)])), (Show::Problems, tf("filter.problems", &[("n", &n_bad)]))];
            if n_old > 0 {
                chips.push((Show::Old, tf("filter.old", &[("n", &n_old)])));
            }
            for (s, chip) in chips {
                let on = show == s;
                let g = ui.painter().layout_no_wrap(chip, sans(12.0), pal().TEXT);
                let (rect, resp) = ui.allocate_exact_size(Vec2::new(g.size().x + 16.0, 24.0), Sense::click());
                let col = if on { pal().TAG_BLUE } else { pal().TAG_GRAY };
                ui.painter().rect_filled(rect, CornerRadius::same(12), if resp.hovered() && !on { pal().TAB_HOVER } else { col.0 });
                ui.painter().galley(Pos2::new(rect.left() + 8.0, rect.center().y - g.size().y / 2.0), g, col.1);
                if resp.on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
                    show = s;
                }
            }
            if filtered {
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let r = ui.add(egui::Label::new(rt(t("filter.clear"), sans(14.0), pal().LINK)).sense(Sense::click()));
                    if r.on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
                        clear = true;
                    }
                });
            }
        });
        ui.add_space(12.0);
        let rows: Vec<usize> = base.iter().copied().filter(|&i| show == Show::All || Self::status_of(&res.reports[i]) == show).collect();

        // Header with a tick box for every row shown.
        let w = ui.available_width();
        let (hr, _) = ui.allocate_exact_size(Vec2::new(w, 40.0), Sense::hover());
        let c_mod = hr.right() - 620.0;
        let c_files = hr.right() - 500.0;
        let c_size = hr.right() - 440.0;
        let c_status = hr.right() - 350.0;
        let c_packed = hr.right() - 170.0;
        let p = ui.painter();
        p.rect_filled(hr, CornerRadius::ZERO, pal().BORDER);
        let y = hr.center().y;
        p.text(Pos2::new(hr.left() + 128.0, y), Align2::LEFT_CENTER, t("col.assembly"), semi(14.0), pal().TEXT);
        p.text(Pos2::new(c_mod, y), Align2::LEFT_CENTER, t("col.modified"), semi(14.0), pal().TEXT);
        p.text(Pos2::new(c_files, y), Align2::LEFT_CENTER, t("col.files"), semi(14.0), pal().TEXT);
        p.text(Pos2::new(c_size, y), Align2::LEFT_CENTER, t("col.size"), semi(14.0), pal().TEXT);
        p.text(Pos2::new(c_status, y), Align2::LEFT_CENTER, t("col.status"), semi(14.0), pal().TEXT);
        p.text(Pos2::new(c_packed, y), Align2::LEFT_CENTER, t("col.packed"), semi(14.0), pal().TEXT);
        let all_on = !rows.is_empty() && rows.iter().all(|&i| self.pick.contains(&res.reports[i].top));
        let cb = Rect::from_center_size(Pos2::new(hr.left() + 24.0, y), Vec2::splat(16.0));
        paint_checkbox(ui.painter(), cb, all_on);
        let mut tick_all: Option<bool> = None;
        if ui.interact(cb.expand(10.0), ui.scope_id().with("tick_all"), Sense::click()).on_hover_text(t("check.tick_shown")).clicked() {
            tick_all = Some(!all_on);
        }

        let mut toggle_open: Option<PathBuf> = None;
        let mut toggle_pick: Option<PathBuf> = None;
        let mut wanted: Vec<PathBuf> = Vec::new();
        let mut big: Option<PathBuf> = None;
        let (mut m_show, mut m_sort) = (self.miss_show, self.miss_sort);
        ui.vertical(|ui| {
            ui.spacing_mut().item_spacing.y = 0.0;
            for &i in &rows {
                let r = &res.reports[i];
                let open = self.expanded.as_ref() == Some(&r.top);
                let on = self.pick.contains(&r.top);
                let w = ui.available_width();
                let (rect, resp) = ui.allocate_exact_size(Vec2::new(w, 56.0), Sense::click());
                let box_r = Rect::from_min_size(rect.min, Vec2::new(48.0, 56.0));
                let box_resp = ui.interact(box_r, ui.scope_id().with(("pick", &r.top)), Sense::click());
                let p = ui.painter();
                let hovered = resp.hovered() || box_resp.hovered();
                p.rect_filled(rect, CornerRadius::ZERO, if open { pal().LAYER_SELECTED } else if hovered { pal().LAYER_HOVER } else { pal().LAYER });
                if !open {
                    p.line_segment([rect.left_bottom(), rect.right_bottom()], Stroke::new(1.0, pal().BORDER));
                }
                paint_checkbox(p, Rect::from_center_size(box_r.center(), Vec2::splat(16.0)), on);
                let th = Rect::from_min_size(Pos2::new(rect.left() + 48.0, rect.top() + 6.0), Vec2::new(60.0, 44.0));
                p.rect_filled(th, CornerRadius::ZERO, pal().BG);
                if ui.is_rect_visible(rect) {
                    wanted.push(r.top.clone());
                }
                if let Some(Some(tex)) = self.previews.get(&r.top) {
                    p.image(tex.id(), th, Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)), Color32::WHITE);
                }
                let name = r.top.file_stem().unwrap_or_default().to_string_lossy().to_string();
                let dir = r.top.parent().map(|d| pack::rel_to(roots, d)).unwrap_or_default();
                let x = rect.left() + 128.0;
                paint_text(p, Pos2::new(x, rect.top() + 10.0), Align2::LEFT_TOP, &name, sans(14.0), pal().TEXT, c_mod - x - 16.0);
                paint_text(p, Pos2::new(x, rect.top() + 30.0), Align2::LEFT_TOP, &dir, sans(12.0), pal().TEXT2, c_mod - x - 16.0);
                let cy = rect.center().y;
                let newest = self.newest.get(&r.top).copied().unwrap_or(0);
                p.text(Pos2::new(c_mod, cy), Align2::LEFT_CENTER, fmt_unix_date(newest), mono(12.0), pal().TEXT);
                p.text(Pos2::new(c_files, cy), Align2::LEFT_CENTER, (r.included.len() + r.drawings.len()).to_string(), mono(12.0), pal().TEXT);
                p.text(Pos2::new(c_size, cy), Align2::LEFT_CENTER, fmt_bytes(r.bytes), mono(12.0), pal().TEXT);
                let (tag_t, c) = status_tag(r);
                let largest = r.missing_by_size().first().and_then(|&i| r.missing_info[i].as_ref()).map(|x| x.largest_mm()).filter(|&v| v > 0.0);
                match largest {
                    Some(v) => {
                        paint_tag(p, Pos2::new(c_status, cy - 8.0), &tag_t, c);
                        p.text(Pos2::new(c_status, cy + 15.0), Align2::LEFT_CENTER, tf("check.largest", &[("size", &fmt_len(v))]), sans(12.0), pal().TEXT2);
                    }
                    None => paint_tag(p, Pos2::new(c_status, cy), &tag_t, c),
                }
                match self.history.get(&r.top) {
                    Some(&when) if newest > when => paint_tag(p, Pos2::new(c_packed, cy), &t("packed.changed"), pal().TAG_BLUE),
                    Some(&when) => paint_tag(p, Pos2::new(c_packed, cy), &fmt_unix_date(when), pal().TAG_GRAY),
                    None => {
                        p.text(Pos2::new(c_packed, cy), Align2::LEFT_CENTER, t("packed.never"), sans(12.0), pal().TEXT2);
                    }
                }
                if let Some(&when) = self.history.get(&r.top) {
                    let tr = Rect::from_min_size(Pos2::new(c_packed, rect.top()), Vec2::new(rect.right() - c_packed, 56.0));
                    ui.interact(tr, ui.scope_id().with(("packed", &r.top)), Sense::hover()).on_hover_text(tf("packed.tip", &[("date", &fmt_unix_date(when))]));
                }
                if box_resp.on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
                    toggle_pick = Some(r.top.clone());
                } else if resp.on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
                    toggle_open = Some(r.top.clone());
                }
                if open {
                    wanted.push(r.top.clone());
                    egui::Frame::new().fill(pal().LAYER_SELECTED).inner_margin(Margin { left: 48, right: 16, top: 0, bottom: 16 }).show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        self.details(ui, r, roots, &mut wanted, &mut big, &mut m_show, &mut m_sort);
                    });
                    let lr = ui.min_rect();
                    ui.painter().line_segment([Pos2::new(lr.left(), ui.cursor().top()), Pos2::new(lr.right(), ui.cursor().top())], Stroke::new(1.0, pal().BORDER));
                }
            }
        });
        if rows.is_empty() {
            ui.add_space(16.0);
            ui.label(rt(t("filter.none"), sans(14.0), pal().TEXT2));
        }
        // Count and a quick way to tick every row shown.
        ui.add_space(12.0);
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 8.0;
            ui.label(rt(tf("check.shown", &[("n", &rows.len()), ("total", &res.reports.len())]), sans(12.0), pal().TEXT2));
            if !rows.is_empty() {
                let txt = if all_on { t("check.untick_shown") } else { tf("check.tick_shown_n", &[("n", &rows.len())]) };
                let l = ui.add(egui::Label::new(rt(txt, sans(12.0), pal().LINK)).sense(Sense::click()));
                if l.on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
                    tick_all = Some(!all_on);
                }
            }
        });
        let shown: Vec<PathBuf> = rows.iter().map(|&i| res.reports[i].top.clone()).collect();
        self.show = show;
        if let Some(on) = tick_all {
            for p in shown {
                if on {
                    self.pick.insert(p);
                } else {
                    self.pick.remove(&p);
                }
            }
        }
        if let Some(p) = toggle_pick {
            if !self.pick.remove(&p) {
                self.pick.insert(p);
            }
        }
        if let Some(t) = toggle_open {
            self.expanded = if self.expanded.as_ref() == Some(&t) { None } else { Some(t) };
        }
        if big.is_some() {
            self.big_preview = big;
        }
        self.miss_show = m_show;
        self.miss_sort = m_sort;
        if clear {
            self.show = Show::All;
            self.tops_only = true;
            self.f_packed = PackedF::All;
            self.f_age = AgeF::Any;
            self.f_size = SizeF::Any;
            self.search.clear();
        }
        self.want_previews(wanted);
    }

    /// Step 3: the folders searched for parts, with a way to add more when
    /// something is missing. Adding or removing a folder checks again.
    fn search_panel(&mut self, ui: &mut egui::Ui, missing: usize, hint: Option<String>) {
        let mut remove: Option<usize> = None;
        let mut add = false;
        section(ui, &t("search.title"), &t("search.help"), |ui| {
            let kind = if missing > 0 { Kind::Primary } else { Kind::Tertiary };
            if button(ui, &t("search.add"), kind, 0.0, 40.0, true).on_hover_text(t("search.add_tip")).clicked() {
                add = true;
            }
        });
        ui.vertical(|ui| {
            ui.spacing_mut().item_spacing.y = 1.0;
            let rows: Vec<(PathBuf, bool)> = self.project.iter().map(|p| (p.clone(), false)).chain(self.extra.iter().map(|p| (p.clone(), true))).collect();
            for (i, (path, removable)) in rows.iter().enumerate() {
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 0.0;
                    let w = ui.available_width();
                    let (rect, _) = ui.allocate_exact_size(Vec2::new(w, 40.0), Sense::hover());
                    let p = ui.painter();
                    p.rect_filled(rect, CornerRadius::ZERO, pal().LAYER);
                    let tag_w = if *removable { 40.0 } else { 200.0 };
                    paint_text(p, Pos2::new(rect.left() + 16.0, rect.center().y), Align2::LEFT_CENTER, &path.display().to_string(), sans(14.0), pal().TEXT, w - tag_w - 32.0);
                    if *removable {
                        let xr = Rect::from_center_size(Pos2::new(rect.right() - 20.0, rect.center().y), Vec2::splat(32.0));
                        let resp = ui.interact(xr, ui.make_persistent_id(("remove-extra", i)), Sense::click());
                        let p = ui.painter();
                        if resp.hovered() {
                            p.rect_filled(xr, CornerRadius::ZERO, pal().LAYER_HOVER);
                        }
                        let st = Stroke::new(1.3, pal().TEXT2);
                        let c = xr.center();
                        p.line_segment([c + Vec2::new(-4.0, -4.0), c + Vec2::new(4.0, 4.0)], st);
                        p.line_segment([c + Vec2::new(-4.0, 4.0), c + Vec2::new(4.0, -4.0)], st);
                        if resp.on_hover_text(t("search.remove")).on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
                            remove = Some(i - 1);
                        }
                    } else {
                        p.text(Pos2::new(rect.right() - 16.0, rect.center().y), Align2::RIGHT_CENTER, t("search.assembly_folder"), sans(12.0), pal().TEXT2);
                    }
                });
            }
        });
        // where the missing files were last saved
        if let (true, Some(h)) = (missing > 0, hint) {
            ui.add_space(8.0);
            egui::Frame::new().fill(pal().WARN_BG).inner_margin(Margin::symmetric(16, 8)).show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.horizontal(|ui| {
                    let (r, _) = ui.allocate_exact_size(Vec2::splat(16.0), Sense::hover());
                    icon_warn(ui.painter(), r.center(), 7.0);
                    ui.add_space(4.0);
                    ui.add(egui::Label::new(rt(tf("search.hint", &[("path", &h)]), sans(14.0), pal().TEXT)).wrap());
                });
            });
        }
        if let Some(i) = remove {
            let mut e = self.extra.clone();
            e.remove(i);
            self.set_extra(e);
        }
        if add {
            let start = self.extra.last().cloned().or_else(|| self.project.as_ref().and_then(|p| p.parent().map(Path::to_path_buf)));
            self.open_folder_dialog(&ui.ctx().clone(), PickFor::Extra, t("search.dialog"), start, true);
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn details(&self, ui: &mut egui::Ui, r: &Report, roots: &[PathBuf], wanted: &mut Vec<PathBuf>, big: &mut Option<PathBuf>, show: &mut MissShow, sort: &mut MissSort) {
        ui.spacing_mut().item_spacing = Vec2::new(16.0, 8.0);
        ui.add_space(8.0);
        ui.horizontal_top(|ui| {
            // picture: click to see it large
            let (rect, resp) = ui.allocate_exact_size(Vec2::new(288.0, 216.0), Sense::click());
            ui.painter().rect_filled(rect, CornerRadius::ZERO, pal().LAYER);
            match self.previews.get(&r.top) {
                Some(Some(tex)) => {
                    ui.painter().image(tex.id(), rect, Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)), Color32::WHITE);
                    if resp.on_hover_text(t("details.enlarge")).on_hover_cursor(egui::CursorIcon::ZoomIn).clicked() {
                        *big = Some(r.top.clone());
                    }
                }
                Some(None) => {
                    ui.painter().text(rect.center(), Align2::CENTER_CENTER, t("details.no_preview"), sans(12.0), pal().TEXT2);
                }
                None => {
                    ui.painter().text(rect.center(), Align2::CENTER_CENTER, t("details.loading"), sans(12.0), pal().TEXT2);
                }
            }
            ui.vertical(|ui| {
                ui.set_max_width(640.0);
                ui.spacing_mut().item_spacing.y = 6.0;
                ui.label(rt(r.top.file_name().unwrap_or_default().to_string_lossy(), sans(20.0), pal().TEXT));
                let total = r.included.len() + r.missing.len();
                let mut line = if r.missing.is_empty() {
                    tf(
                        "details.summary",
                        &[("parts", &tn("details.parts", r.part_count(), &[])), ("subs", &tn("details.subs", r.sub_count(), &[])), ("size", &fmt_bytes(r.bytes))],
                    )
                } else {
                    format!("{} · {}", tf("details.found", &[("found", &r.included.len()), ("total", &total)]), fmt_bytes(r.bytes))
                };
                if !r.drawings.is_empty() {
                    line += &format!(" · {}", tn("details.drawings", r.drawings.len(), &[]));
                }
                if let Some(d) = r.top_size_mm {
                    line += &format!(" · {}", fmt_dims(d));
                }
                ui.label(rt(line, sans(14.0), pal().TEXT2));
                if r.is_clean() && r.guessed.is_empty() {
                    ui.label(rt(t("details.all_found"), sans(14.0), pal().TEXT2));
                }
                if !r.missing.is_empty() {
                    let mut msg = String::new();
                    if let Some(&i) = r.missing_by_size().first() {
                        if let Some(inf) = r.missing_info[i].as_ref().filter(|x| x.size_mm.is_some()) {
                            let name = saved_name(&r.missing[i].0).to_string();
                            let size = fmt_len(inf.largest_mm());
                            msg = if inf.asm {
                                tf("details.largest_sub", &[("name", &name), ("size", &size), ("files", &tn("details.files", inf.files_below, &[]))])
                            } else {
                                tf("details.largest", &[("name", &name), ("size", &size)])
                            };
                        }
                    }
                    let small = r.missing_info.iter().flatten().filter(|x| x.size_mm.is_some() && x.largest_mm() < 50.0).count();
                    if small > 0 {
                        msg += &format!(" {}", tn("details.small", small, &[]));
                    }
                    notification(ui, pal().RED, &tn("details.missing_n", r.missing.len(), &[]), |ui| {
                        if !msg.is_empty() {
                            ui.label(rt(msg.trim(), sans(14.0), pal().TEXT));
                        }
                        ui.label(rt(t("details.copy_hint"), sans(12.0), pal().TEXT2));
                    });
                    ui.label(rt(t("details.drawn_hint"), sans(12.0), pal().TEXT2));
                }
                if !r.ambiguous.is_empty() {
                    notification(ui, Color32::from_rgb(0xf1, 0xc2, 0x1b), &t("details.same_name_title"), |ui| {
                        for (saved, used, _) in r.ambiguous.iter().take(3) {
                            let n = saved.rsplit(['\\', '/']).next().unwrap_or(saved);
                            ui.label(rt(tf("details.same_name_used", &[("name", &n), ("path", &pack::rel_to(roots, used))]), sans(12.0), pal().TEXT));
                        }
                    });
                }
                if !r.guessed.is_empty() {
                    notification(ui, pal().BLUE, &t("details.old_title"), |ui| {
                        ui.label(rt(t("details.old_text"), sans(12.0), pal().TEXT));
                    });
                }
                for w in &r.warnings {
                    ui.label(rt(w, sans(12.0), pal().TEXT2));
                }
            });
        });

        // Missing files: every one, with picture, size and count.
        if !r.missing.is_empty() {
            ui.add_space(16.0);
            let subs = r.missing_info.iter().flatten().filter(|x| x.asm).count();
            ui.horizontal_top(|ui| {
                ui.spacing_mut().item_spacing.x = 16.0;
                let text_w = (ui.available_width() - 190.0 - 150.0 - 2.0 * 16.0).max(240.0);
                ui.vertical(|ui| {
                    ui.set_width(text_w);
                    ui.spacing_mut().item_spacing.y = 4.0;
                    ui.add_space(16.0);
                    ui.label(rt(tf("details.missing_section", &[("n", &tn("details.files", r.missing.len(), &[]))]), semi(16.0), pal().TEXT));
                    ui.label(rt(t("details.missing_help"), sans(12.0), pal().TEXT2));
                });
                ui.spacing_mut().interact_size.y = 40.0;
                ui.spacing_mut().button_padding = Vec2::new(12.0, 10.0);
                let mut opts = vec![(MissShow::All, tf("details.show_all", &[("n", &r.missing.len())])), (MissShow::Big, t("details.show_big"))];
                if subs > 0 {
                    opts.push((MissShow::Subs, t("details.show_subs")));
                }
                combo(ui, "miss_show", &t("details.show"), 190.0, show, &opts);
                combo(ui, "miss_sort", &t("details.sort"), 150.0, sort, &[(MissSort::Size, t("details.sort_size")), (MissSort::Name, t("details.sort_name"))]);
            });
            ui.add_space(4.0);
            let mut order = r.missing_by_size();
            if *sort == MissSort::Name {
                order.sort_by_key(|&i| saved_name(&r.missing[i].0).to_lowercase());
            }
            let order: Vec<usize> = order
                .into_iter()
                .filter(|&i| {
                    let inf = r.missing_info[i].as_ref();
                    match show {
                        MissShow::All => true,
                        MissShow::Big => inf.map(|x| x.largest_mm() > 50.0).unwrap_or(false),
                        MissShow::Subs => inf.map(|x| x.asm).unwrap_or(false),
                    }
                })
                .collect();
            if order.is_empty() {
                ui.label(rt(t("details.none_shown"), sans(14.0), pal().TEXT2));
            }
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing = Vec2::new(16.0, 24.0);
                for i in order {
                    let (saved, parent) = &r.missing[i];
                    let key = missing_key(parent, saved);
                    wanted.push(key.clone());
                    let mut lines: Vec<(String, FontId, Color32)> = Vec::new();
                    if let Some(inf) = &r.missing_info[i] {
                        if let Some(d) = inf.size_mm {
                            lines.push((fmt_dims(d), mono(12.0), pal().TEXT));
                        }
                        let what = if inf.asm {
                            tf("details.sub", &[("files", &tn("details.files", inf.files_below, &[]))])
                        } else if !inf.config.is_empty() && inf.config != "Default" {
                            tf("details.config", &[("c", &inf.config)])
                        } else {
                            t("details.part")
                        };
                        lines.push((format!("{} · {}", tn("details.count", inf.count, &[]), what), sans(12.0), pal().TEXT2));
                    }
                    let dir = saved.rfind(['\\', '/']).map(|k| saved[..k].to_string()).unwrap_or_default();
                    lines.push((dir, mono(12.0), pal().TEXT_OFF));
                    self.tile(ui, &key, saved_name(saved), &lines, true, saved.clone(), big);
                }
            });
        }

        // Every file in the zip.
        ui.add_space(16.0);
        ui.label(rt(tf("details.in_zip", &[("n", &(r.included.len() + r.drawings.len()))]), semi(16.0), pal().TEXT));
        ui.add_space(4.0);
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = Vec2::new(16.0, 24.0);
            for p in r.included.iter().chain(r.drawings.iter()) {
                wanted.push(p.clone());
                let mut lines = Vec::new();
                let size = if p == &r.top { r.top_size_mm } else { r.info.get(p).and_then(|i| i.size_mm) };
                if let Some(d) = size {
                    lines.push((fmt_dims(d), mono(12.0), pal().TEXT2));
                }
                let n = p.file_name().unwrap_or_default().to_string_lossy().to_string();
                self.tile(ui, p, &n, &lines, false, pack::rel_to(roots, p), big);
            }
        });
    }

    /// A picture with a name and lines below it. A missing file gets a red
    /// line on top. Click the picture to see it large.
    #[allow(clippy::too_many_arguments)]
    fn tile(&self, ui: &mut egui::Ui, key: &Path, name: &str, lines: &[(String, FontId, Color32)], missing: bool, hover: String, big: &mut Option<PathBuf>) {
        let w = 200.0;
        let pic_h = 150.0;
        let h = 3.0 + pic_h + 6.0 + 18.0 + 16.0 * lines.len() as f32;
        let (rect, resp) = ui.allocate_exact_size(Vec2::new(w, h), Sense::click());
        if !ui.is_rect_visible(rect) {
            return;
        }
        let p = ui.painter();
        if missing {
            p.rect_filled(Rect::from_min_size(rect.min, Vec2::new(w, 3.0)), CornerRadius::ZERO, pal().RED);
        }
        let img = Rect::from_min_size(rect.min + Vec2::new(0.0, 3.0), Vec2::new(w, pic_h));
        p.rect_filled(img, CornerRadius::ZERO, Color32::WHITE);
        let has = match self.previews.get(key) {
            Some(Some(tex)) => {
                let s = tex.resolution_vec2();
                let k = (img.width() / s.x).min(img.height() / s.y);
                p.image(tex.id(), Rect::from_center_size(img.center(), s * k), Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)), Color32::WHITE);
                true
            }
            Some(None) => {
                let txt = if missing { t("details.no_3d") } else { t("details.no_preview") };
                p.text(img.center(), Align2::CENTER_CENTER, txt, sans(12.0), Color32::from_gray(0x6f));
                false
            }
            None => {
                p.text(img.center(), Align2::CENTER_CENTER, t("details.loading"), sans(12.0), Color32::from_gray(0x6f));
                false
            }
        };
        let mut y = img.bottom() + 6.0;
        paint_text(p, Pos2::new(rect.left(), y), Align2::LEFT_TOP, name, sans(14.0), pal().TEXT, w);
        y += 18.0;
        for (txt, font, col) in lines {
            paint_text(p, Pos2::new(rect.left(), y), Align2::LEFT_TOP, txt, font.clone(), *col, w);
            y += 16.0;
        }
        let resp = resp.on_hover_text(hover);
        if has && resp.on_hover_cursor(egui::CursorIcon::ZoomIn).clicked() {
            *big = Some(key.to_path_buf());
        }
    }

    fn footer_check(&mut self, ui: &mut egui::Ui) {
        let picked = self.to_pack();
        let n = picked.len();
        let bytes: u64 = picked.iter().map(|r| r.bytes).sum();
        let bad = picked.iter().filter(|r| !r.is_clean()).count();
        let mut msg = if n == 0 { t("check.footer_none") } else { tf("check.footer_n", &[("n", &tn("check.picked", n, &[])), ("size", &fmt_bytes(bytes))]) };
        if bad > 0 {
            msg += &format!(" · {}", tn("check.footer_bad", bad, &[]));
        }
        ui.label(rt(msg, sans(14.0), pal().TEXT));
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if button(ui, &t("check.continue"), Kind::Primary, 220.0, 64.0, n > 0).clicked() {
                self.stage = Stage::Review;
            }
            if button(ui, &t("common.back"), Kind::Secondary, 160.0, 64.0, true).clicked() {
                self.stage = Stage::Select;
            }
        });
    }

    /// A preview picture at full size, over the page. Esc or a click outside closes it.
    fn big_preview_modal(&mut self, ctx: &egui::Context) {
        let Some(p) = self.big_preview.clone() else { return };
        let Some(Some(tex)) = self.previews.get(&p) else {
            self.big_preview = None;
            return;
        };
        let tex = tex.clone();
        let screen = ctx.content_rect();
        let mut close = false;
        let m = egui::Modal::new(egui::Id::unique("big_preview")).frame(egui::Frame::new().fill(pal().LAYER).inner_margin(Margin::same(16))).show(ctx, |ui| {
            ui.spacing_mut().item_spacing.y = 8.0;
            let miss = split_missing_key(&p);
            ui.horizontal(|ui| {
                let title = match &miss {
                    Some((_, saved)) => saved_name(saved).to_string(),
                    None => p.file_name().unwrap_or_default().to_string_lossy().to_string(),
                };
                ui.label(rt(title, semi(16.0), pal().TEXT));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let r = ui.add(egui::Label::new(rt(t("common.close"), sans(14.0), pal().LINK)).sense(Sense::click()));
                    if r.on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
                        close = true;
                    }
                });
            });
            let size = tex.resolution_vec2();
            let s = ((screen.width() - 96.0) / size.x).min((screen.height() - 160.0) / size.y).min(1.5);
            let (rect, resp) = ui.allocate_exact_size(size * s, Sense::click());
            ui.painter().image(tex.id(), rect, Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)), Color32::WHITE);
            if resp.clicked() {
                close = true;
            }
            match &miss {
                Some((parent, saved)) => {
                    ui.label(rt(saved, mono(12.0), pal().TEXT2));
                    ui.label(rt(tf("details.drawn", &[("asm", &parent.file_name().unwrap_or_default().to_string_lossy())]), sans(12.0), pal().TEXT2));
                }
                None => {
                    ui.label(rt(pack::rel_to(&self.roots, &p), sans(12.0), pal().TEXT2));
                }
            }
        });
        if close || m.should_close() {
            self.big_preview = None;
        }
    }

    // ------------------------------------------------------------ 4 pack: where and what name

    fn review(&mut self, ui: &mut egui::Ui) {
        egui::ScrollArea::vertical().id_salt("reviewpage").auto_shrink([false, false]).show(ui, |ui| {
            ui.set_width(ui.available_width() - 16.0);
            self.review_page(ui);
        });
    }

    /// Step 4: the zip format, the zip names and where to save. Nothing is
    /// written until Pack is pressed.
    fn review_page(&mut self, ui: &mut egui::Ui) {
        page_title(ui, &t("review.title"), &t("review.subtitle"));

        // 1. how: two cards with the description always visible
        section(ui, &t("select.format"), "", |_| {});
        let mut pick: Option<pack::Format> = None;
        let gap = 16.0;
        let cw = (ui.available_width() - gap) / 2.0;
        let cards = [(pack::Format::Onshape, "onshape"), (pack::Format::PackAndGo, "pack_and_go")];
        let galleys: Vec<_> = cards.iter().map(|(_, k)| ui.painter().layout(t(&format!("format.{k}_tip")), sans(12.0), pal().TEXT2, cw - 64.0)).collect();
        let ch = 16.0 + 20.0 + 4.0 + galleys.iter().map(|g| g.size().y).fold(0.0, f32::max) + 16.0;
        ui.horizontal_top(|ui| {
            ui.spacing_mut().item_spacing.x = gap;
            for ((f, key), g) in cards.iter().zip(galleys) {
                let on = self.format == *f;
                let (rect, resp) = ui.allocate_exact_size(Vec2::new(cw, ch), Sense::click());
                let p = ui.painter();
                p.rect_filled(rect, CornerRadius::ZERO, if resp.hovered() && !on { pal().LAYER_HOVER } else { pal().LAYER });
                if on {
                    p.rect_stroke(rect.shrink(1.0), CornerRadius::ZERO, Stroke::new(2.0, pal().BLUE), egui::StrokeKind::Inside);
                }
                let c = Pos2::new(rect.left() + 24.0, rect.top() + 26.0);
                p.circle_stroke(c, 7.0, Stroke::new(1.0, if on { pal().BLUE } else { pal().TEXT }));
                if on {
                    p.circle_filled(c, 4.0, pal().BLUE);
                }
                p.text(Pos2::new(rect.left() + 44.0, rect.top() + 16.0), Align2::LEFT_TOP, t(&format!("format.{key}")), semi(14.0), pal().TEXT);
                p.galley(Pos2::new(rect.left() + 44.0, rect.top() + 40.0), g, pal().TEXT2);
                if resp.on_hover_cursor(egui::CursorIcon::PointingHand).clicked() && !on {
                    pick = Some(*f);
                }
            }
        });
        if let Some(f) = pick {
            self.change_format(f);
            return;
        }
        ui.add_space(SECTION_GAP);

        // 2. what: one row per assembly, with the zip name to edit
        section(ui, &t("review.zips"), &t("review.zips_help"), |_| {});
        let pick = self.pick.clone();
        let onshape = self.format == pack::Format::Onshape;
        let roots = self.roots.clone();
        let Some(res) = self.result.as_mut() else { return };
        // names in use, to warn about two zips with the same name
        let mut count: HashMap<String, usize> = HashMap::new();
        for r in res.reports.iter().filter(|r| pick.contains(&r.top)) {
            let custom = pack::clean_zip_stem(&r.zip_stem);
            let stem = if custom.is_empty() { r.top.file_stem().unwrap_or_default().to_string_lossy().to_string() } else { custom };
            *count.entry(stem.to_lowercase()).or_default() += 1;
        }
        let w = ui.available_width();
        let c_name = 16.0 + w * 0.4;
        let c_files = w - 150.0;
        let c_size = w - 80.0;
        let (hr, _) = ui.allocate_exact_size(Vec2::new(w, 40.0), Sense::hover());
        let p = ui.painter();
        p.rect_filled(hr, CornerRadius::ZERO, pal().BORDER);
        p.text(Pos2::new(hr.left() + 16.0, hr.center().y), Align2::LEFT_CENTER, t("col.assembly"), semi(14.0), pal().TEXT);
        p.text(Pos2::new(hr.left() + c_name, hr.center().y), Align2::LEFT_CENTER, t("review.col_name"), semi(14.0), pal().TEXT);
        p.text(Pos2::new(hr.left() + c_files, hr.center().y), Align2::LEFT_CENTER, t("col.files"), semi(14.0), pal().TEXT);
        p.text(Pos2::new(hr.left() + c_size, hr.center().y), Align2::LEFT_CENTER, t("col.size"), semi(14.0), pal().TEXT);
        ui.vertical(|ui| {
            ui.spacing_mut().item_spacing.y = 0.0;
            for r in res.reports.iter_mut().filter(|r| pick.contains(&r.top)) {
                let packed = true;
                let incomplete = (!r.is_clean()).then(|| tf("review.incomplete", &[("status", &status_tag(r).0)]));
                let default_stem = r.top.file_stem().unwrap_or_default().to_string_lossy().to_string();
                let custom = pack::clean_zip_stem(&r.zip_stem);
                let stem = if custom.is_empty() { default_stem.clone() } else { custom };
                let renamed = stem.to_lowercase() != default_stem.to_lowercase();
                let dup = packed && count.get(&stem.to_lowercase()).copied().unwrap_or(0) > 1;
                let note = if dup {
                    Some((tf("review.duplicate", &[("name", &stem)]), pal().RED))
                } else if packed && renamed && onshape {
                    Some((tf("review.onshape_name", &[("name", &default_stem)]), pal().TEXT2))
                } else {
                    None
                };
                let fg = if packed { pal().TEXT } else { pal().TEXT_OFF };
                egui::Frame::new().fill(pal().LAYER).inner_margin(Margin { left: 16, right: 16, top: 10, bottom: 10 }).show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    let row = ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = 8.0;
                        ui.allocate_ui_with_layout(Vec2::new(c_name - 24.0, 36.0), egui::Layout::top_down(egui::Align::Min), |ui| {
                            ui.set_width(c_name - 24.0);
                            ui.spacing_mut().item_spacing.y = 2.0;
                            ui.label(rt(&default_stem, sans(14.0), fg));
                            ui.label(rt(r.top.parent().map(|d| pack::rel_to(&roots, d)).unwrap_or_default(), sans(12.0), pal().TEXT2));
                            if let Some(msg) = &incomplete {
                                ui.label(rt(msg, sans(12.0), pal().RED));
                            }
                        });
                        if r.zip_stem.is_empty() {
                            r.zip_stem = default_stem.clone();
                        }
                        let edit_w = (c_files - c_name - 120.0).max(120.0);
                        ui.add(egui::TextEdit::singleline(&mut r.zip_stem).desired_width(edit_w).font(sans(14.0)).margin(Margin::symmetric(8, 6)))
                            .on_hover_text(t("review.name_tip"));
                        ui.label(rt(".zip", sans(14.0), pal().TEXT2));
                        if renamed {
                            let rr = ui.add(egui::Label::new(rt(t("review.reset"), sans(12.0), pal().LINK)).sense(Sense::click()));
                            if rr.on_hover_text(tf("review.reset_tip", &[("name", &default_stem)])).on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
                                r.zip_stem = default_stem.clone();
                            }
                        }
                    });
                    let rr = row.response.rect;
                    let y = rr.top() + 18.0;
                    let left = ui.min_rect().left() - 16.0;
                    ui.painter().text(Pos2::new(left + c_files, y), Align2::LEFT_CENTER, (r.included.len() + r.drawings.len()).to_string(), mono(12.0), fg);
                    ui.painter().text(Pos2::new(left + c_size, y), Align2::LEFT_CENTER, fmt_bytes(r.bytes), mono(12.0), fg);
                    if let Some((msg, c)) = note {
                        ui.add_space(4.0);
                        ui.label(rt(msg, sans(12.0), c));
                    }
                });
                let (line, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 1.0), Sense::hover());
                ui.painter().rect_filled(line, CornerRadius::ZERO, pal().BORDER);
            }
        });
        ui.add_space(SECTION_GAP);

        // 3. where
        let helper = t("review.run_folder");
        let is_custom = self.dest.is_some();
        let mut reset = false;
        section(ui, &t("review.save_to"), &helper, |ui| {
            if is_custom {
                let r = ui.add(egui::Label::new(rt(t("check.default"), sans(14.0), pal().LINK)).sense(Sense::click()));
                if r.on_hover_text(t("check.default_tip")).on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
                    reset = true;
                }
            }
        });
        if reset {
            save_setting("destination.txt", "");
            self.dest = None;
        }
        let dest = self.dest.clone().unwrap_or_else(|| self.default_dest());
        let mut choose = false;
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 0.0;
            let w = ui.available_width() - 160.0;
            let (rect, resp) = ui.allocate_exact_size(Vec2::new(w, 40.0), Sense::click());
            ui.painter().rect_filled(rect, CornerRadius::ZERO, if resp.hovered() { pal().LAYER_HOVER } else { pal().LAYER });
            ui.painter().line_segment([rect.left_bottom(), rect.right_bottom()], Stroke::new(1.0, pal().BORDER_STRONG));
            paint_text(ui.painter(), Pos2::new(rect.left() + 16.0, rect.center().y), Align2::LEFT_CENTER, &dest.display().to_string(), sans(14.0), pal().TEXT, w - 32.0);
            if resp.on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
                choose = true;
            }
            ui.add_space(16.0);
            if button(ui, &t("select.choose_folder"), Kind::Tertiary, 144.0, 40.0, true).clicked() {
                choose = true;
            }
        });
        if choose {
            let start = if dest.is_dir() { Some(dest.clone()) } else { self.project.clone() };
            self.open_folder_dialog(&ui.ctx().clone(), PickFor::Dest, t("check.dest_dialog"), start, false);
        }
        ui.add_space(24.0);
    }

    fn footer_review(&mut self, ui: &mut egui::Ui) {
        let n = self.to_pack().len();
        let bytes: u64 = self.to_pack().iter().map(|r| r.bytes).sum();
        ui.label(rt(tf("review.footer", &[("zips", &tn("review.zip_count", n, &[])), ("size", &fmt_bytes(bytes))]), sans(14.0), pal().TEXT));
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            let label_t = if n == 0 { t("check.pack_none") } else { tn("check.pack", n, &[]) };
            if button(ui, &label_t, Kind::Primary, 220.0, 64.0, n > 0 && !self.dialog_open).clicked() {
                self.start_pack();
            }
            if button(ui, &t("common.back"), Kind::Secondary, 160.0, 64.0, true).clicked() {
                self.stage = Stage::Check;
            }
        });
    }

    // ------------------------------------------------------------ 3 pack

    fn packing(&mut self, ui: &mut egui::Ui) {
        let p = &self.progress;
        ui.spacing_mut().item_spacing.y = 0.0;
        ui.label(rt(t("pack.title"), light(28.0), pal().TEXT));
        ui.add_space(4.0);
        let dest = self.dest.clone().unwrap_or_else(|| self.default_dest());
        ui.label(rt(tf("pack.subtitle", &[("path", &dest.display())]), sans(14.0), pal().TEXT2));
        ui.add_space(24.0);

        let done = p.done_bytes + p.zip_bytes;
        let frac = if p.total_bytes > 0 { done as f32 / p.total_bytes as f32 } else { 0.0 };
        let el = p.started.elapsed().as_secs_f64();
        let left = if frac > 0.03 && el > 2.0 { format!(" {}", tf("pack.left", &[("time", &fmt_secs(el / frac as f64 - el))])) } else { String::new() };
        egui::Frame::new().fill(pal().LAYER).inner_margin(Margin::same(16)).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.spacing_mut().item_spacing.y = 8.0;
            ui.horizontal(|ui| {
                ui.label(rt(t("pack.all"), sans(14.0), pal().TEXT));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.label(rt(format!("{}{left}", tf("progress.of", &[("n", &p.n.saturating_sub(1)), ("total", &p.total)])), sans(14.0), pal().TEXT));
                });
            });
            progress_bar(ui, frac, 8.0, pal().BLUE);
            ui.add_space(16.0);
            ui.horizontal(|ui| {
                ui.label(rt(&p.name, semi(14.0), pal().TEXT));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.label(rt(tf("pack.zip_files", &[("n", &p.file_n), ("total", &p.file_total), ("size", &fmt_bytes(p.zip_bytes))]), mono(12.0), pal().TEXT2));
                });
            });
            progress_bar(ui, if p.file_total > 0 { p.file_n as f32 / p.file_total as f32 } else { 0.0 }, 8.0, pal().TEXT);
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 4.0;
                ui.label(rt(t("pack.adding"), sans(12.0), pal().TEXT2));
                ui.label(rt(&p.file_name, mono(12.0), pal().TEXT));
                if !p.file_from.is_empty() {
                    ui.label(rt(tf("pack.from", &[("dir", &p.file_from)]), sans(12.0), pal().TEXT2));
                }
            });
        });
        ui.add_space(16.0);

        let w = ui.available_width();
        let (hr, _) = ui.allocate_exact_size(Vec2::new(w, 40.0), Sense::hover());
        ui.painter().rect_filled(hr, CornerRadius::ZERO, pal().BORDER);
        ui.painter().text(Pos2::new(hr.left() + 40.0, hr.center().y), Align2::LEFT_CENTER, t("col.finished"), semi(14.0), pal().TEXT);
        ui.painter().text(Pos2::new(hr.right() - 140.0, hr.center().y), Align2::LEFT_CENTER, t("col.files"), semi(14.0), pal().TEXT);
        ui.painter().text(Pos2::new(hr.right() - 16.0, hr.center().y), Align2::RIGHT_CENTER, t("col.size"), semi(14.0), pal().TEXT);
        egui::ScrollArea::vertical().id_salt("finished").stick_to_bottom(true).auto_shrink([false, false]).show(ui, |ui| {
            ui.spacing_mut().item_spacing.y = 0.0;
            for (name, files, bytes) in &p.finished {
                let (rect, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 40.0), Sense::hover());
                let pa = ui.painter();
                pa.rect_filled(rect, CornerRadius::ZERO, pal().LAYER);
                pa.line_segment([rect.left_bottom(), rect.right_bottom()], Stroke::new(1.0, pal().BORDER));
                icon_check(pa, Pos2::new(rect.left() + 20.0, rect.center().y), 7.0, pal().GREEN);
                pa.text(Pos2::new(rect.left() + 40.0, rect.center().y), Align2::LEFT_CENTER, name, sans(14.0), pal().TEXT);
                pa.text(Pos2::new(rect.right() - 140.0, rect.center().y), Align2::LEFT_CENTER, files.to_string(), mono(12.0), pal().TEXT2);
                pa.text(Pos2::new(rect.right() - 16.0, rect.center().y), Align2::RIGHT_CENTER, fmt_bytes(*bytes), mono(12.0), pal().TEXT2);
            }
        });
    }

    fn footer_packing(&mut self, ui: &mut egui::Ui) {
        let stopping = self.stop.load(Ordering::Relaxed);
        ui.label(rt(
            if stopping { t("pack.stopping") } else { t("pack.footer") },
            sans(14.0),
            pal().TEXT2,
        ));
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if button(ui, &t("pack.stop"), Kind::Secondary, 160.0, 64.0, !stopping).clicked() {
                self.stop.store(true, Ordering::Relaxed);
            }
        });
    }

    // ------------------------------------------------------------ 4 done

    fn done(&mut self, ui: &mut egui::Ui) {
        egui::ScrollArea::vertical().id_salt("donepage").auto_shrink([false, false]).show(ui, |ui| {
            ui.set_width(ui.available_width() - 16.0);
            self.done_page(ui);
        });
    }

    fn done_page(&mut self, ui: &mut egui::Ui) {
        let tops: Vec<PathBuf> = match &self.result {
            Some(r) => r.reports.iter().filter(|r| !r.zip_path.as_os_str().is_empty()).map(|r| r.top.clone()).collect(),
            None => return,
        };
        for t in &tops {
            self.want_preview(t);
        }
        let mut go_find = false;
        let Some(res) = &self.result else { return };
        let packed: Vec<&Report> = res.reports.iter().filter(|r| !r.zip_path.as_os_str().is_empty()).collect();
        let not_packed = res.reports.len() - packed.len();
        let files: usize = packed.iter().map(|r| r.included.len() + r.drawings.len()).sum();
        let bytes: u64 = packed.iter().map(|r| r.bytes).sum();
        let secs = self.progress.started.elapsed().as_secs_f64();
        let roots = self.roots.clone();

        // Title: what happened, with the numbers and where it went.
        ui.spacing_mut().item_spacing.y = 0.0;
        let title = if let Some(e) = &self.error {
            tf("done.failed", &[("error", e)])
        } else if res.stopped {
            tn("done.stopped", packed.len(), &[])
        } else {
            tn("done.title", packed.len(), &[])
        };
        ui.horizontal_top(|ui| {
            let (ir, _) = ui.allocate_exact_size(Vec2::new(32.0, 40.0), Sense::hover());
            let c = Pos2::new(ir.center().x, ir.top() + 18.0);
            if self.error.is_some() || res.stopped {
                icon_warn(ui.painter(), c, 14.0);
            } else {
                icon_check(ui.painter(), c, 14.0, pal().GREEN);
            }
            ui.add_space(12.0);
            ui.vertical(|ui| {
                ui.label(rt(title, light(28.0), pal().TEXT));
                ui.add_space(8.0);
                let mut job = LayoutJob::default();
                let sum = tf("done.summary", &[("files", &tn("details.files", files, &[])), ("size", &fmt_bytes(bytes)), ("time", &fmt_secs(secs))]);
                job.append(&format!("{sum} {} ", t("done.saved_in")), 0.0, egui::TextFormat::simple(sans(14.0), pal().TEXT2));
                if let Some(d) = &res.run_dir {
                    job.append(&d.display().to_string(), 0.0, egui::TextFormat::simple(mono(12.0), pal().TEXT));
                }
                job.wrap.max_width = ui.available_width();
                ui.label(job);
            });
        });
        ui.add_space(24.0);

        // Assemblies that were not packed, and how to get them packed.
        if not_packed > 0 && !res.stopped {
            egui::Frame::new().fill(pal().WARN_BG).inner_margin(Margin::symmetric(16, 12)).show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.horizontal_top(|ui| {
                    let (r, _) = ui.allocate_exact_size(Vec2::new(16.0, 20.0), Sense::hover());
                    let c = r.center();
                    ui.painter().circle_filled(c, 7.0, Color32::from_rgb(0xf1, 0xc2, 0x1b));
                    ui.painter().line_segment([Pos2::new(c.x, c.y - 3.5), Pos2::new(c.x, c.y + 1.0)], Stroke::new(1.6, Color32::from_rgb(0x16, 0x16, 0x16)));
                    ui.painter().circle_filled(Pos2::new(c.x, c.y + 3.5), 1.0, Color32::from_rgb(0x16, 0x16, 0x16));
                    ui.add_space(8.0);
                    ui.vertical(|ui| {
                        ui.spacing_mut().item_spacing.y = 4.0;
                        ui.label(rt(tn("done.warn", not_packed, &[]), semi(14.0), pal().TEXT));
                        let msg = match top_missing_folder(res) {
                            Some(d) => tf("done.top_dir", &[("dir", &d)]),
                            None => t("done.add_missing"),
                        };
                        ui.add(egui::Label::new(rt(msg, sans(14.0), pal().TEXT)).wrap());
                        let l = ui.add(egui::Label::new(rt(t("done.goto_find"), sans(14.0), pal().LINK)).sense(Sense::click()));
                        if l.on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
                            go_find = true;
                        }
                    });
                });
            });
            ui.add_space(SECTION_GAP);
        }

        // One row per zip.
        if !packed.is_empty() {
            section(ui, &t("done.zips"), &t("done.zips_help"), |_| {});
            let w = ui.available_width();
            let show = t("done.show");
            let show_w = ui.painter().layout_no_wrap(show.clone(), sans(14.0), pal().LINK).size().x;
            for r in &packed {
                let (rect, _) = ui.allocate_exact_size(Vec2::new(w, 64.0), Sense::hover());
                let p = ui.painter();
                p.rect_filled(rect, CornerRadius::ZERO, pal().LAYER);
                p.line_segment([rect.left_bottom(), rect.right_bottom()], Stroke::new(1.0, pal().BORDER));
                let th = Rect::from_min_size(Pos2::new(rect.left() + 16.0, rect.top() + 8.0), Vec2::new(64.0, 48.0));
                p.rect_filled(th, CornerRadius::ZERO, pal().BG);
                if let Some(Some(tex)) = self.previews.get(&r.top) {
                    p.image(tex.id(), th, Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)), Color32::WHITE);
                }
                let right = rect.right() - 16.0;
                let c_show = right - show_w;
                let c_tag = c_show - 24.0 - 150.0;
                let c_size = c_tag - 16.0 - 72.0;
                let c_files = c_size - 16.0 - 72.0;
                let x = th.right() + 16.0;
                let name = r.zip_path.file_name().unwrap_or_default().to_string_lossy().to_string();
                paint_text(p, Pos2::new(x, rect.top() + 14.0), Align2::LEFT_TOP, &name, sans(14.0), pal().TEXT, c_files - x - 16.0);
                let folder = r.top.parent().map(|d| pack::rel_to(&roots, d)).unwrap_or_default();
                paint_text(p, Pos2::new(x, rect.top() + 34.0), Align2::LEFT_TOP, &folder, sans(12.0), pal().TEXT2, c_files - x - 16.0);
                let cy = rect.center().y;
                p.text(Pos2::new(c_files, cy), Align2::LEFT_CENTER, tn("details.files", r.included.len() + r.drawings.len(), &[]), mono(12.0), pal().TEXT);
                p.text(Pos2::new(c_size, cy), Align2::LEFT_CENTER, fmt_bytes(r.bytes), mono(12.0), pal().TEXT);
                let (tag, col) = status_tag(r);
                paint_tag(p, Pos2::new(c_tag, cy), &tag, col);
                let lr = Rect::from_min_size(Pos2::new(c_show, cy - 10.0), Vec2::new(show_w, 20.0));
                let resp = ui.interact(lr, ui.make_persistent_id(("show", &r.zip_path)), Sense::click());
                let col = if resp.hovered() { pal().TEXT } else { pal().LINK };
                ui.painter().text(lr.left_center(), Align2::LEFT_CENTER, &show, sans(14.0), col);
                if resp.on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
                    reveal(&r.zip_path);
                }
            }
            ui.add_space(SECTION_GAP);
        }

        // The report and the next steps, side by side.
        let pg = self.format == pack::Format::PackAndGo;
        let mut open_pdf: Option<PathBuf> = None;
        ui.spacing_mut().item_spacing.x = 16.0;
        ui.columns(2, |cols| {
            let card = |ui: &mut egui::Ui, title: &str, body: &mut dyn FnMut(&mut egui::Ui)| {
                egui::Frame::new().fill(pal().LAYER).inner_margin(Margin::same(16)).show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.spacing_mut().item_spacing.y = 12.0;
                    ui.label(rt(title, semi(16.0), pal().TEXT));
                    body(ui);
                });
            };
            card(&mut cols[0], &t("done.report"), &mut |ui| {
                match (&res.pdf, &res.pdf_error) {
                    (Some((path, pages)), _) => {
                        ui.horizontal(|ui| {
                            let (r, _) = ui.allocate_exact_size(Vec2::new(32.0, 40.0), Sense::hover());
                            pdf_icon(ui.painter(), r);
                            ui.add_space(12.0);
                            ui.vertical(|ui| {
                                ui.spacing_mut().item_spacing.y = 4.0;
                                ui.label(rt(path.file_name().unwrap_or_default().to_string_lossy(), mono(12.0), pal().TEXT));
                                ui.add(egui::Label::new(rt(tn("done.report_pages", *pages, &[]), sans(12.0), pal().TEXT2)).wrap());
                            });
                        });
                        let l = ui.add(egui::Label::new(rt(t("done.open_report"), sans(14.0), pal().LINK)).sense(Sense::click()));
                        if l.on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
                            open_pdf = Some(path.clone());
                        }
                        ui.label(rt(t("done.report_text"), sans(12.0), pal().TEXT2));
                    }
                    (None, Some(e)) => {
                        ui.add(egui::Label::new(rt(tf("done.report_failed", &[("error", e)]), sans(14.0), pal().TEXT2)).wrap());
                    }
                    (None, None) => {
                        ui.label(rt("export_report.txt", mono(12.0), pal().TEXT));
                    }
                }
            });
            card(&mut cols[1], &t("done.next"), &mut |ui| {
                let steps: Vec<(String, String)> = if pg {
                    vec![(t("done.pg.1.title"), t("done.pg.1.text")), (t("done.pg.2.title"), t("done.pg.2.text"))]
                } else {
                    vec![(t("done.flat.1.title"), t("done.flat.1.text")), (t("done.flat.2.title"), t("done.flat.2.text"))]
                };
                let steps = steps.into_iter().chain(std::iter::once((t("done.send.title"), t("done.send.text"))));
                for (i, (h, txt)) in steps.enumerate() {
                    ui.horizontal_top(|ui| {
                        let (r, _) = ui.allocate_exact_size(Vec2::splat(24.0), Sense::hover());
                        ui.painter().circle_filled(r.center(), 12.0, pal().BORDER);
                        ui.painter().text(r.center(), Align2::CENTER_CENTER, (i + 1).to_string(), semi(12.0), pal().TEXT);
                        ui.add_space(12.0);
                        ui.vertical(|ui| {
                            ui.spacing_mut().item_spacing.y = 2.0;
                            ui.label(rt(h, semi(14.0), pal().TEXT));
                            ui.add(egui::Label::new(rt(txt, sans(14.0), pal().TEXT2)).wrap());
                        });
                    });
                }
            });
        });
        if let Some(p) = open_pdf {
            open_path(&p);
        }
        if go_find {
            self.unsplit();
            self.stage = Stage::Check;
        }
    }

    fn footer_done(&mut self, ui: &mut egui::Ui) {
        let r = ui.add(egui::Label::new(rt(t("done.again"), sans(14.0), pal().LINK)).sense(Sense::click()));
        if r.on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
            self.result = None;
            self.rest.clear();
            self.stage = Stage::Select;
        }
        let (dir, rep) = match &self.result {
            Some(r) => (r.run_dir.clone(), r.pdf.as_ref().map(|p| p.0.clone()).or_else(|| r.report_path.clone())),
            None => (None, None),
        };
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if button(ui, &t("done.open_folder"), Kind::Primary, 220.0, 64.0, dir.is_some()).clicked() {
                if let Some(d) = &dir {
                    open_path(d);
                }
            }
            if button(ui, &t("done.open_report"), Kind::Secondary, 180.0, 64.0, rep.is_some()).clicked() {
                if let Some(r) = &rep {
                    open_path(r);
                }
            }
        });
    }
}

fn combo<T: PartialEq + Copy>(ui: &mut egui::Ui, id: &str, title: &str, w: f32, value: &mut T, opts: &[(T, String)]) {
    ui.vertical(|ui| {
        ui.spacing_mut().item_spacing.y = 4.0;
        label(ui, title);
        let cur = opts.iter().find(|o| o.0 == *value).map(|o| o.1.clone()).unwrap_or_default();
        egui::ComboBox::from_id_salt(id).width(w).selected_text(rt(cur, sans(14.0), pal().TEXT)).show_ui(ui, |ui| {
            for (v, l) in opts {
                ui.selectable_value(value, *v, rt(l, sans(14.0), pal().TEXT));
            }
        });
    });
}

fn status_tag(r: &Report) -> (String, (Color32, Color32)) {
    if !r.missing.is_empty() {
        (tn("status.missing", r.missing.len(), &[]), pal().TAG_RED)
    } else if !r.unreadable.is_empty() {
        (t("status.unreadable"), pal().TAG_RED)
    } else if !r.name_clashes.is_empty() {
        (t("status.clash"), pal().TAG_RED)
    } else if !r.ambiguous.is_empty() {
        (t("status.same_name"), pal().TAG_RED)
    } else if !r.guessed.is_empty() {
        (t("status.old"), pal().TAG_BLUE)
    } else {
        (t("status.complete"), pal().TAG_GREEN)
    }
}

fn top_missing_folder(res: &RunResult) -> Option<String> {
    let mut counts: HashMap<String, usize> = HashMap::new();
    for r in &res.reports {
        for (saved, _) in &r.missing {
            let parts: Vec<&str> = saved.split(['\\', '/']).collect();
            if parts.len() > 2 {
                *counts.entry(parts[..parts.len().min(4) - 1].join("\\")).or_default() += 1;
            }
        }
    }
    counts.into_iter().max_by_key(|c| c.1).map(|c| c.0)
}

fn notification(ui: &mut egui::Ui, accent: Color32, title: &str, body: impl FnOnce(&mut egui::Ui)) {
    let r = egui::Frame::new().fill(pal().LAYER).inner_margin(Margin { left: 16, right: 16, top: 12, bottom: 12 }).show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.spacing_mut().item_spacing.y = 4.0;
        ui.label(rt(title, semi(14.0), pal().TEXT));
        body(ui);
    });
    let rect = r.response.rect;
    ui.painter().line_segment([rect.left_top() + Vec2::new(1.5, 0.0), rect.left_bottom() + Vec2::new(1.5, 0.0)], Stroke::new(3.0, accent));
}

fn paint_checkbox(p: &egui::Painter, r: Rect, on: bool) {
    if on {
        p.rect_filled(r, CornerRadius::same(1), pal().TEXT);
        p.line_segment([Pos2::new(r.left() + 3.5, r.center().y), Pos2::new(r.left() + 6.5, r.bottom() - 4.0)], Stroke::new(1.6, pal().LAYER));
        p.line_segment([Pos2::new(r.left() + 6.5, r.bottom() - 4.0), Pos2::new(r.right() - 3.0, r.top() + 4.0)], Stroke::new(1.6, pal().LAYER));
    } else {
        p.rect_stroke(r, CornerRadius::same(1), Stroke::new(1.0, pal().TEXT), StrokeKind::Inside);
    }
}

/// Flat menu buttons for the dark header bar.
fn header_menu_style(ui: &mut egui::Ui) {
    let hover_bg = Color32::from_rgb(0x33, 0x33, 0x33);
    let w = &mut ui.visuals_mut().widgets;
    for s in [&mut w.inactive, &mut w.hovered, &mut w.active, &mut w.open] {
        s.bg_stroke = Stroke::NONE;
    }
    w.inactive.weak_bg_fill = Color32::TRANSPARENT;
    w.hovered.weak_bg_fill = hover_bg;
    w.active.weak_bg_fill = hover_bg;
    w.open.weak_bg_fill = hover_bg;
    ui.spacing_mut().button_padding = Vec2::new(12.0, 14.0);
}

/// Opens a web address in the default browser.
fn open_url(url: &str) {
    if !url.starts_with("https://") {
        return;
    }
    #[cfg(target_os = "macos")]
    let _ = std::process::Command::new("open").arg(url).spawn();
    #[cfg(windows)]
    let _ = std::process::Command::new("rundll32").args(["url.dll,FileProtocolHandler", url]).spawn();
    #[cfg(all(not(windows), not(target_os = "macos")))]
    let _ = std::process::Command::new("xdg-open").arg(url).spawn();
}

fn unix_now() -> u64 {
    SystemTime::now().duration_since(SystemTime::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0)
}

/// An automatic check runs when the last good one is more than 20 hours old.
fn update_due() -> bool {
    let last = load_setting("last_update_check.txt").and_then(|s| s.parse::<u64>().ok()).unwrap_or(0);
    unix_now().saturating_sub(last) > 20 * 3600
}

/// Opens the folder with the file selected where the system can.
fn reveal(p: &Path) {
    #[cfg(target_os = "macos")]
    let _ = std::process::Command::new("open").arg("-R").arg(p).spawn();
    #[cfg(windows)]
    let _ = std::process::Command::new("explorer").arg(format!("/select,{}", p.display())).spawn();
    #[cfg(all(not(windows), not(target_os = "macos")))]
    if let Some(d) = p.parent() {
        open_path(d);
    }
}

/// A page with a folded corner and a red "PDF" band.
fn pdf_icon(p: &egui::Painter, r: Rect) {
    let (x, y) = (r.left(), r.top());
    let edge = Stroke::new(1.0, pal().TEXT2);
    let pts = vec![Pos2::new(x + 2.0, y + 1.0), Pos2::new(x + 22.0, y + 1.0), Pos2::new(x + 30.0, y + 9.0), Pos2::new(x + 30.0, y + 39.0), Pos2::new(x + 2.0, y + 39.0)];
    p.add(egui::Shape::convex_polygon(pts, Color32::WHITE, edge));
    p.line_segment([Pos2::new(x + 22.0, y + 1.0), Pos2::new(x + 22.0, y + 9.0)], edge);
    p.line_segment([Pos2::new(x + 22.0, y + 9.0), Pos2::new(x + 30.0, y + 9.0)], edge);
    let band = Rect::from_min_size(Pos2::new(x + 6.0, y + 24.0), Vec2::new(20.0, 10.0));
    p.rect_filled(band, CornerRadius::ZERO, Color32::from_rgb(0xda, 0x1e, 0x28));
    p.text(band.center(), Align2::CENTER_CENTER, "PDF", semi(7.0), Color32::WHITE);
}

fn open_path(p: &Path) {
    #[cfg(target_os = "macos")]
    let _ = std::process::Command::new("open").arg(p).spawn();
    #[cfg(windows)]
    let _ = std::process::Command::new("explorer").arg(p).spawn();
    #[cfg(all(not(windows), not(target_os = "macos")))]
    let _ = std::process::Command::new("xdg-open").arg(p).spawn();
}

fn settings_file(name: &str) -> Option<PathBuf> {
    let base = if cfg!(windows) {
        std::env::var_os("APPDATA").map(PathBuf::from)
    } else if cfg!(target_os = "macos") {
        std::env::var_os("HOME").map(|h| PathBuf::from(h).join("Library/Application Support"))
    } else {
        std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".config"))
    }?;
    Some(base.join("SW Pack").join(name))
}

fn is_asm(p: &Path) -> bool {
    p.extension().is_some_and(|e| e.eq_ignore_ascii_case("sldasm"))
}

/// The pack history: one line per assembly, "unix seconds<TAB>path".
fn load_history() -> HashMap<PathBuf, i64> {
    load_setting("pack_history.txt")
        .unwrap_or_default()
        .lines()
        .filter_map(|l| {
            let (t, p) = l.split_once('\t')?;
            Some((PathBuf::from(p), t.parse().ok()?))
        })
        .collect()
}

fn save_history(h: &HashMap<PathBuf, i64>) {
    let mut v: Vec<String> = h.iter().map(|(p, t)| format!("{t}\t{}", p.to_string_lossy())).collect();
    v.sort();
    save_setting("pack_history.txt", &v.join("\n"));
}

fn fmt_unix_date(secs: i64) -> String {
    jiff::Timestamp::from_second(secs).map(|ts| ts.to_zoned(jiff::tz::TimeZone::system()).strftime("%Y-%m-%d").to_string()).unwrap_or_default()
}

fn load_setting(name: &str) -> Option<String> {
    let s = std::fs::read_to_string(settings_file(name)?).ok()?;
    let s = s.trim().to_string();
    (!s.is_empty()).then_some(s)
}

fn save_setting(name: &str, value: &str) {
    if let Some(f) = settings_file(name) {
        let _ = f.parent().map(std::fs::create_dir_all);
        let _ = std::fs::write(f, value.as_bytes());
    }
}
