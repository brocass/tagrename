//! The main window: state, layout, menus, toolbars, folder tree,
//! file list and status bar.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::time::Instant;

use egui::Context;

use crate::data::{self, Field, MusicFile, TagFields, ALL_FIELDS};
use crate::mask;
use crate::tools::{self, ArtistTool, TrackFormat};
use crate::ui_dialogs;

/// The "Filter by" dropdown, in the original's exact order. The original
/// populates ComboBoxFilterBy from the file list's column list at runtime
/// (sub_c9419c @ 0xc9419c: for each of the 51 columns at
/// (form+0xcc0)+0x294+8, Items.Add(column name); the selected index is
/// restored from the Config key `FilterByItemIndex`). The full order is
/// proven twice: the filter engine sub_8413fc @ 0x8413fc switches over
/// the dropdown index (jump table at 0x8414c0, 51 cases) and the column
/// text provider sub_83d600 @ 0x83d600 (jump table at 0x83d64a) reads the
/// same fields in the same order (case addresses ascending = index):
///
/// File Name(+0x18) Artist(+0x8c) Album(+0x94) Title(+0x90) Year(+0x98)
/// Genre(+0x9c) Comment(+0xa0) Track #(+0xa4) Composer(+0xa8)
/// Orig. Artist(+0xac) Bitrate(+0x30) Time(+0x2c) Hz(+0x38) BPM(+0xbc)
/// Cover Art(flag) Copyright(+0xb0) URL(+0xb4) [string +0xb8]
/// Lyrics(+0xc0) Date Modified(+0x40/+0x44) [blank column, always " "]
/// Encoded by(+0x48) Mood(+0xc8) Disc #(+0xcc) Album Artist(+0xd0)
/// Conductor(+0xd4) ISRC #(+0xf8) Catalog #(+0x100) Label(+0xfc)
/// Subfolder(+0x20) Compilation(flag) Remixed by(+0x104)
/// Grouping(+0x108) Subtitle(+0x10c) Rating(+0x110) Lyricist(+0xd8)
/// File Ext.(ext of +0x18) Initial Key(+0x13c) Sort Title(+0x70)
/// Sort Artist(+0x74) Sort Album Artist(+0x78) Sort Album(+0x7c)
/// Sort Composer(+0x80) Sort Show(+0x84) [date +0xc] [date +0x4]
/// Bit Depth(+0x4c) Cover Size(+0x64) Cover Dimensions(+0x68/+0x6c)
/// Cover Format(+0x60) Tag Version(+0x58).
///
/// Corrections from this decompile pass: index 12 is the Hz column
/// (case 0x83d881 reads the SAMPLE RATE +0x38: DSD64/DSD128/DSD256 names
/// for 2822400/5644800/11289600, otherwise IntToStr of the raw rate) —
/// there is no Size column and no field +0x38 is a size anywhere (the
/// rename engine's %khz divides the same +0x38 by 1000); and the column
/// at index 20 (between Date Modified and Encoded by) returns the literal
/// " " (0x83dca0) — no case reads a numeric rating +0xc4 at all, so the
/// old "Rating (number)" entry was a mislabel and is dropped.
///
/// Entries the rebuild's model does not store (the flag fields, the
/// unnamed +0xb8 column, the dates, the blank index-20 column, the
/// cover-art size/dimensions/format, Subfolder, Grouping, Subtitle and
/// the six sort fields) are left out, so the list below is the
/// original's order minus those.
pub const FILTER_FIELDS: &[&str] = &[
    "File name",
    "Artist",
    "Album",   // the original really lists Album before Title (+0x94 before +0x90)
    "Title",
    "Year",
    "Genre",
    "Comment",
    "Track #",
    "Composer",
    "Orig. Artist",
    "Bitrate",
    "Time",
    "Hz", // case 0x83d881: the sample rate, DSD names or the raw number
    "Subfolders",
    "BPM",
    "Copyright",
    "URL",
    "Lyrics",
    "Encoded by",
    "Mood",
    "Disc #",
    "Album Artist",
    "Conductor",
    "ISRC #",
    "Catalog #",
    "Label",
    "Compilation",
    "Remixed by",
    "Rating",
    "Lyricist",
    "File Ext.",
    "Initial Key",
    "Bit Depth",
    "Tag Version",
];

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ViewMode {
    All,
    Id3v2,
    Wma,
    Vorbis,
    Mp4,
    Ape,
}

impl ViewMode {
    pub fn label(self) -> &'static str {
        match self {
            ViewMode::All => "All",
            ViewMode::Id3v2 => "ID3v2",
            ViewMode::Wma => "Wma",
            ViewMode::Vorbis => "Ogg/Flac",
            ViewMode::Mp4 => "Mp4/M4a",
            ViewMode::Ape => "APEv2",
        }
    }

    fn matches(self, f: &MusicFile) -> bool {
        match self {
            ViewMode::All => true,
            ViewMode::Id3v2 => f.tag_kind == "ID3v2" || f.tag_kind == "ID3v1",
            ViewMode::Wma => f.tag_kind == "WMA",
            ViewMode::Vorbis => f.tag_kind == "Vorbis",
            ViewMode::Mp4 => f.tag_kind == "MP4",
            ViewMode::Ape => f.tag_kind == "APEv2",
        }
    }
}

/// Where the folder-tree roots are kept between runs: one path per line
/// in the person's config folder (AppData on Windows, XDG on Linux).
fn roots_file() -> Option<PathBuf> {
    config_file("roots.txt")
}

pub fn config_file(name: &str) -> Option<PathBuf> {
    if cfg!(test) {
        return Some(std::env::temp_dir().join(format!("tagrename_test_{}_{}", name, std::process::id())));
    }
    #[cfg(windows)]
    {
        // Windows has no XDG_CONFIG_HOME. Use the per-user AppData folder so
        // a portable EXE remembers its settings just like an installed one.
        let base = std::env::var_os("APPDATA")
            .or_else(|| std::env::var_os("LOCALAPPDATA"))
            .map(PathBuf::from)
            .or_else(|| {
                std::env::var_os("USERPROFILE")
                    .map(|p| PathBuf::from(p).join("AppData").join("Roaming"))
            })?;
        Some(base.join("Tag-Rename").join(name))
    }
    #[cfg(not(windows))]
    {
        let base = std::env::var_os("XDG_CONFIG_HOME")
            .map(PathBuf::from)
            .filter(|p| p.is_absolute())
            .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".config")))?;
        Some(base.join("tagrename").join(name))
    }
}

/// The file list's columns, in the order the person arranged them, with
/// the width they dragged each one to and whether it is shown.
pub fn load_columns() -> Vec<ColumnState> {
    let defaults = crate::ui_layout::default_columns();
    let Some(file) = config_file("columns.txt") else { return defaults };
    let Ok(text) = std::fs::read_to_string(file) else { return defaults };
    let mut out: Vec<ColumnState> = Vec::new();
    for line in text.lines() {
        let parts: Vec<&str> = line.split_whitespace().collect();
        if parts.len() != 3 {
            continue;
        }
        let (Ok(id), Ok(width), Ok(visible)) =
            (parts[0].parse::<usize>(), parts[1].parse::<f32>(), parts[2].parse::<bool>())
        else {
            continue;
        };
        if id < crate::ui_layout::COLS.len() && !out.iter().any(|c| c.id == id) {
            out.push(ColumnState { id, width: width.clamp(MIN_COL_W, 900.0), visible });
        }
    }
    for d in &defaults {
        if !out.iter().any(|c| c.id == d.id) {
            out.push(*d);
        }
    }
    if !out.iter().any(|c| c.visible) {
        return defaults;
    }
    out
}

pub fn save_columns(cols: &[ColumnState]) {
    let Some(file) = config_file("columns.txt") else { return };
    if let Some(dir) = file.parent() {
        let _ = std::fs::create_dir_all(dir);
    }
    let body: String = cols
        .iter()
        .map(|c| format!("{} {} {}\n", c.id, c.width, c.visible))
        .collect();
    let _ = std::fs::write(file, body);
}

/// The roots saved by an earlier run, in the order they were added.
pub fn load_roots() -> Vec<PathBuf> {
    let Some(file) = roots_file() else { return Vec::new() };
    let Ok(text) = std::fs::read_to_string(file) else { return Vec::new() };
    let mut roots: Vec<PathBuf> = Vec::new();
    for line in text.lines().map(str::trim).filter(|l| !l.is_empty()) {
        let p = PathBuf::from(line);
        if !roots.contains(&p) {
            roots.push(p);
        }
    }
    roots
}

fn save_roots(roots: &[PathBuf]) {
    let Some(file) = roots_file() else { return };
    if let Some(dir) = file.parent() {
        let _ = std::fs::create_dir_all(dir);
    }
    let body: String = roots.iter().map(|p| format!("{}\n", p.display())).collect();
    let _ = std::fs::write(file, body);
}

/// The two file name masks and the saved masks, kept between runs in
/// masks.txt: one line per mask kind plus one "saved" line per saved
/// mask. `folder` is newer; older files simply don't have it.
/// The mask both file-name tools start with. The original used two
/// different defaults; the person asked for this single one instead.
const DEFAULT_FILE_MASK: &str = "%6 - %1 - %2";
const LEGACY_RENAME_MASK: &str = "%1 - %2";
const LEGACY_F2T_MASK: &str = "%1-%2";
/// Folder names rarely want the track number; artist is the safest default.
const DEFAULT_FOLDER_MASK: &str = "%1";

pub fn load_masks() -> Option<(String, String, String, Vec<String>)> {
    let file = config_file("masks.txt")?;
    let text = std::fs::read_to_string(file).ok()?;
    let mut rename = None;
    let mut f2t = None;
    let mut folder = None;
    let mut saved: Vec<String> = Vec::new();
    for line in text.lines() {
        if let Some(v) = line.strip_prefix("rename ") {
            rename = Some(v.to_string());
        } else if let Some(v) = line.strip_prefix("f2t ") {
            f2t = Some(v.to_string());
        } else if let Some(v) = line.strip_prefix("folder ") {
            folder = Some(v.to_string());
        } else if let Some(v) = line.strip_prefix("saved ") {
            let v = v.trim().to_string();
            if !v.is_empty() && !saved.contains(&v) {
                saved.push(v);
            }
        }
    }
    // Treat the two old defaults as unset so existing configs pick up the
    // new default too, while any genuinely custom mask is left alone.
    let rename = rename.filter(|m| m != LEGACY_RENAME_MASK && m != LEGACY_F2T_MASK);
    let f2t = f2t.filter(|m| m != LEGACY_RENAME_MASK && m != LEGACY_F2T_MASK);
    let folder = folder.filter(|m| !m.trim().is_empty());
    Some((
        rename.unwrap_or_else(|| DEFAULT_FILE_MASK.into()),
        f2t.unwrap_or_else(|| DEFAULT_FILE_MASK.into()),
        folder.unwrap_or_else(|| DEFAULT_FOLDER_MASK.into()),
        saved,
    ))
}

fn save_masks(rename: &str, f2t: &str, folder: &str, saved: &[String]) {
    let Some(file) = config_file("masks.txt") else { return };
    if let Some(dir) = file.parent() {
        let _ = std::fs::create_dir_all(dir);
    }
    let mut body = format!("rename {rename}\nf2t {f2t}\nfolder {folder}\n");
    for s in saved {
        body.push_str(&format!("saved {s}\n"));
    }
    let _ = std::fs::write(file, body);
}

/// One rename batch, for Undo.
pub struct UndoBatch {
    pub pairs: Vec<(PathBuf, PathBuf)>, // (new, old)
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum SortColumn {
    Name,
    Title,
    Artist,
    Album,
    Year,
    Track,
    Genre,
    Tag,
    Time,
    Bitrate,
    Size,
    Hz,
    Subfolders,
    AlbumArtist,
}

/// One file-list column: its index in the column table, its width in
/// points, and whether the View > Columns menu shows it.
#[derive(Clone, Copy, PartialEq)]
pub struct ColumnState {
    pub id: usize,
    pub width: f32,
    pub visible: bool,
}

pub const MIN_COL_W: f32 = 30.0;

/// Events from a background folder scan.
pub enum LoadEvent {
    /// Files read so far, and the total that was found (0 until known).
    /// `stuck` names the file the scan is waiting on when nothing has
    /// progressed for a while (a disk wedged on a read).
    Progress {
        done: usize,
        total: usize,
        stuck: Option<String>,
    },
    Done {
        rows: Vec<MusicFile>,
        children: HashMap<PathBuf, Vec<MusicFile>>,
        /// Files whose read never returned (disk wedged); the scan
        /// finished without them.
        unreadable: Vec<PathBuf>,
    },
}

/// A folder expansion running in the background. Expanding an artist
/// folder reads every album subfolder's files - seconds for a folder with
/// many subfolders, so it must not run on the UI thread.
pub struct Expanding {
    pub folder: PathBuf,
    rx: std::sync::mpsc::Receiver<(Vec<MusicFile>, Option<MusicFile>)>,
}

/// A background folder scan running in the background (the person's library holds
/// ~20,000 files in ~1,000 artist folders — reading it on the UI thread
/// would look like a freeze).
pub struct Loading {
    pub folder: PathBuf,
    pub sub: bool,
    pub seen: usize,
    pub total: usize,
    /// The file the scan is currently waiting on when progress has
    /// stalled (a disk wedged on a read).
    pub stuck: Option<String>,
    /// Whether this scan is a Flat File scan (rows are plain files).
    pub flat: bool,
    rx: std::sync::mpsc::Receiver<LoadEvent>,
}

/// One write operation for a single file, performed in order on the
/// worker thread (the order mirrors the old synchronous code paths).
pub enum FileWrite {
    /// Write the ticked tag fields.
    SaveFields { fields: TagFields, checked: Vec<Field> },
    /// Replace the embedded cover art.
    SetCover(Vec<u8>),
    /// Remove the embedded cover art.
    RemoveCover,
    /// Remove every tag from the file.
    RemoveTags,
}

/// A job: the writes for one file row. The row keeps its index and the
/// path it had when the job was queued, so a reload while the writes are
/// still running cannot paste a result into the wrong row. `keep_cover`
/// mirrors whether the row held its cover bytes in memory (bulk scans do
/// not; see `read_file_opts`).
pub struct SaveJob {
    pub index: usize,
    pub path: PathBuf,
    pub keep_cover: bool,
    pub ops: Vec<FileWrite>,
}

pub enum SaveEvent {
    /// The file's writes finished; the re-read result replaces the row
    /// (matched by path — indices can go stale while the list rebuilds).
    Reloaded { path: PathBuf, file: MusicFile },
    /// An album (folder) row re-aggregated after its files changed.
    FolderRow(MusicFile),
    Say(String),
    Warn(String),
}

/// Tag writes running in the background. Writing tags (and re-reading the
/// file afterwards) does several full-file passes per track; on a busy or
/// slow disk that is seconds per file, which freezes the UI when done on
/// the UI thread — the compositor then flags the window as not responding.
pub struct Saving {
    pub label: String,
    rx: std::sync::mpsc::Receiver<SaveEvent>,
}

/// A save waiting its turn while another batch writes.
struct PendingSave {
    label: String,
    jobs: Vec<SaveJob>,
    done: Box<dyn Fn(usize) -> String + Send>,
}

/// The rows Open shows for one folder. `include_subfolders` is the Search
/// Subfolders tick box: when it is off, only music files sitting directly in
/// this folder are listed — a parent/artist folder with no direct songs
/// therefore produces an empty list instead of a row per album.
/// How many files one scan worker reads between progress updates.
const SCAN_PROGRESS_EVERY: usize = 25;

/// Read the audio files with a small pool of workers, keeping the walk
/// order, and report progress through `tx`. Reading a tag does several
/// passes per file; one thread over a FUSE pool mount is so slow that a
/// large flat scan looks frozen — parallel workers plus progress keep it
/// moving visibly.
///
/// The workers pull from a shared queue rather than fixed slices, and
/// they are deliberately not joined at the end: one file can wedge a
/// worker forever (a FUSE request that the pool mount never answers —
/// a failing disk keeps retrying the same sector), and that must not
/// stop the other files from scanning. If nothing progresses for a
/// while, the in-flight files are reported as unreadable and the scan
/// finishes without them.
fn read_rows_parallel(
    slots: Vec<Option<MusicFile>>,
    paths: Vec<(usize, PathBuf)>,
    total: usize,
    tx: &std::sync::mpsc::Sender<LoadEvent>,
) -> (Vec<Option<MusicFile>>, Vec<PathBuf>) {
    let workers = std::thread::available_parallelism()
        .map(|n| n.get())
        .unwrap_or(4)
        .clamp(1, 8);
    if paths.is_empty() {
        return (slots, Vec::new());
    }
    let slots = std::sync::Arc::new(std::sync::Mutex::new(slots));
    let paths = std::sync::Arc::new(paths);
    let next = std::sync::Arc::new(std::sync::atomic::AtomicUsize::new(0));
    let done = std::sync::Arc::new(std::sync::atomic::AtomicUsize::new(0));
    let in_flight: std::sync::Arc<std::sync::Mutex<HashMap<usize, PathBuf>>> = Default::default();
    let last_progress = std::sync::Arc::new(std::sync::atomic::AtomicU64::new(now_millis()));
    for _ in 0..workers {
        let slots = slots.clone();
        let paths = paths.clone();
        let next = next.clone();
        let done = done.clone();
        let in_flight = in_flight.clone();
        let last_progress = last_progress.clone();
        let tx = tx.clone();
        std::thread::spawn(move || loop {
            let i = next.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
            if i >= paths.len() {
                return;
            }
            let (slot, path) = paths[i].clone();
            in_flight.lock().unwrap().insert(i, path.clone());
            let row = data::read_file_opts(&path, false);
            if let Some(s) = slots.lock().unwrap().get_mut(slot) {
                *s = row;
            }
            in_flight.lock().unwrap().remove(&i);
            let n = done.fetch_add(1, std::sync::atomic::Ordering::SeqCst) + 1;
            last_progress.store(now_millis(), std::sync::atomic::Ordering::SeqCst);
            if n % SCAN_PROGRESS_EVERY == 0 || n == total {
                // A failed send means the scan was replaced or
                // cancelled; this worker just finishes its queue.
                let _ = tx.send(LoadEvent::Progress { done: n, total, stuck: None });
            }
        });
    }
    // Wait for every file to be read; a stall longer than the warning
    // threshold is surfaced in the progress line, and after the give-up
    // threshold the wedged reads are abandoned (their worker threads
    // stay blocked on the disk and are simply left to it).
    let warn_after = std::time::Duration::from_secs(20);
    let give_up_after = std::time::Duration::from_secs(90);
    let started = std::time::Instant::now();
    loop {
        std::thread::sleep(std::time::Duration::from_millis(100));
        if done.load(std::sync::atomic::Ordering::SeqCst) >= total {
            break;
        }
        let stalled = std::time::Duration::from_millis(
            now_millis().saturating_sub(last_progress.load(std::sync::atomic::Ordering::SeqCst)),
        );
        if stalled >= give_up_after {
            break;
        }
        if started.elapsed() > warn_after && stalled > warn_after {
            // A quiet probe also notices a cancelled scan: a failed
            // send means the receiver is gone.
            let stuck = in_flight
                .lock()
                .unwrap()
                .values()
                .next()
                .map(|p| p.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default());
            let d = done.load(std::sync::atomic::Ordering::SeqCst);
            if tx
                .send(LoadEvent::Progress { done: d, total, stuck })
                .is_err()
            {
                return (Vec::new(), Vec::new());
            }
        }
    }
    let unreadable: Vec<PathBuf> = in_flight.lock().unwrap().values().cloned().collect();
    let rows = slots.lock().unwrap().clone();
    (rows, unreadable)
}

fn now_millis() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0)
}

/// Builds the per-folder children cache from plain file rows (a Flat
/// File scan's result): rows are grouped by their parent folder, folder
/// rows are aggregated bottom-up, and every ancestor up to `folder`
/// gets an entry. The result is the same arrangement the Search
/// Subfolders scan produces, so both list views are two arrangements of
/// one cache and switching between them needs no rescan. (Folders with
/// no music anywhere beneath them cannot appear — a flat scan never
/// visits them.)
fn derive_tree_cache(
    rows: &[MusicFile],
    folder: &Path,
) -> HashMap<PathBuf, Vec<MusicFile>> {
    let mut by_folder: HashMap<PathBuf, Vec<MusicFile>> = HashMap::new();
    let mut folders: std::collections::BTreeSet<PathBuf> = Default::default();
    for f in rows {
        let parent = f.path.parent().unwrap_or_else(|| folder).to_path_buf();
        if !parent.starts_with(folder) {
            continue;
        }
        by_folder.entry(parent.clone()).or_default().push(f.clone());
        folders.insert(parent.clone());
        // Every ancestor up to the loaded folder needs a folder row too.
        let mut ancestor = parent;
        while let Some(up) = ancestor.parent() {
            if up == folder {
                folders.insert(up.to_path_buf());
                break;
            }
            if !up.starts_with(folder) {
                break;
            }
            folders.insert(up.to_path_buf());
            ancestor = up.to_path_buf();
        }
    }
    // Bottom-up: deepest folders first, so a folder row aggregates its
    // direct file rows plus its subfolders' finished folder rows.
    let mut order: Vec<PathBuf> = folders.into_iter().collect();
    order.sort_by_key(|p| std::cmp::Reverse(p.components().count()));
    let mut built: HashMap<PathBuf, MusicFile> = HashMap::new();
    let mut cache: HashMap<PathBuf, Vec<MusicFile>> = HashMap::new();
    for f in order {
        let mut children = by_folder.remove(&f).unwrap_or_default();
        for (sub, row) in &built {
            if sub.parent() == Some(f.as_path()) {
                children.push(row.clone());
            }
        }
        children.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));
        if let Some(row) = data::aggregate_folder_row(&f, &children) {
            built.insert(f.clone(), row);
        }
        cache.insert(f, children);
    }
    cache
}

/// The checkbox flow's scan, exposed for the env-gated crash repro test.
pub fn scan_folder_rows_pub(
    path: &Path,
    include_subfolders: bool,
    tx: &std::sync::mpsc::Sender<LoadEvent>,
) -> (
    Vec<crate::data::MusicFile>,
    HashMap<PathBuf, Vec<crate::data::MusicFile>>,
    Vec<std::path::PathBuf>,
) {
    let (rows, children, unreadable) = scan_folder_rows(path, include_subfolders, tx);
    (rows, children, unreadable)
}

/// The Search Subfolders scan: reads every audio file below `path` once
/// (parallel, with progress), then derives the folder rows in memory so
/// each folder row carries the values common to all tracks beneath it -
/// an artist whose albums share a genre shows it at the artist level.
/// Also returns the per-folder child rows for instant expansion.
fn scan_folder_rows(
    path: &Path,
    include_subfolders: bool,
    tx: &std::sync::mpsc::Sender<LoadEvent>,
) -> (
    Vec<MusicFile>,
    HashMap<PathBuf, Vec<MusicFile>>,
    Vec<PathBuf>,
) {
    // 1) Walk the tree: every audio file, every folder below `path`.
    let mut all_files: Vec<PathBuf> = Vec::new();
    let mut folders: Vec<PathBuf> = vec![path.to_path_buf()];
    if include_subfolders {
        for e in walkdir::WalkDir::new(path).into_iter().flatten() {
            if e.file_type().is_dir() {
                let n = e.file_name().to_string_lossy().into_owned();
                if !n.starts_with('.') {
                    folders.push(e.path().to_path_buf());
                }
            } else if data::is_audio_file(e.path()) {
                let n = e.file_name().to_string_lossy().into_owned();
                if !n.starts_with('.') {
                    all_files.push(e.path().to_path_buf());
                }
            }
        }
        // walkdir yields the root itself; dedupe.
        folders.sort();
        folders.dedup();
    } else if let Ok(rd) = std::fs::read_dir(path) {
        let mut entries: Vec<_> = rd.flatten().collect();
        entries.sort_by_key(|e| e.file_name().to_string_lossy().to_lowercase());
        for e in entries {
            let p = e.path();
            if p.is_file() && data::is_audio_file(&p) {
                all_files.push(p);
            }
        }
    }

    // 2) Read every file's tags in parallel, keeping the walk order.
    let total = all_files.len();
    let slots = vec![None; total];
    let jobs: Vec<(usize, PathBuf)> = (0..total).zip(all_files.iter().cloned()).collect();
    let (rows, unreadable) = read_rows_parallel(slots, jobs, total, tx);

    // 3) Group the file rows by their parent folder.
    let mut by_folder: HashMap<PathBuf, Vec<MusicFile>> = HashMap::new();
    for (i, fpath) in all_files.iter().enumerate() {
        if let Some(row) = &rows[i] {
            let parent = fpath.parent().unwrap_or(path).to_path_buf();
            by_folder.entry(parent).or_default().push(row.clone());
        }
    }

    // 4) Build the folder rows bottom-up (deepest first): a folder row
    //    aggregates its direct file rows plus its subfolders' folder rows.
    let mut folder_rows: HashMap<PathBuf, MusicFile> = HashMap::new();
    let mut folders_by_depth: Vec<(usize, PathBuf)> = folders
        .iter()
        .map(|f| {
            let depth = f.components().count();
            (depth, f.clone())
        })
        .collect();
    folders_by_depth.sort_by(|a, b| b.0.cmp(&a.0));
    for (_, folder) in folders_by_depth {
        let mut children: Vec<MusicFile> = by_folder.get(&folder).cloned().unwrap_or_default();
        if include_subfolders {
            if let Ok(rd) = std::fs::read_dir(&folder) {
                let mut subnames: Vec<PathBuf> = rd
                    .flatten()
                    .map(|e| e.path())
                    .filter(|p| p.is_dir())
                    .filter(|p| folder_rows.contains_key(p))
                    .collect();
                subnames.sort_by_key(|p| p.file_name().map(|n| n.to_string_lossy().to_lowercase()));
                for sub in subnames {
                    if let Some(row) = folder_rows.get(&sub) {
                        children.push(row.clone());
                    }
                }
            }
        }
        children.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));
        if let Some(row) = data::aggregate_folder_row(&folder, &children) {
            folder_rows.insert(folder.clone(), row);
        }
        by_folder.insert(folder, children);
    }

    // 5) The visible rows: the loaded folder's direct children (folder
    //    rows plus any files directly in it), and the children map for
    //    instant expansion.
    let mut children: HashMap<PathBuf, Vec<MusicFile>> = HashMap::new();
    for (folder, mut kids) in by_folder {
        kids.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));
        children.insert(folder, kids);
    }
    let top = children.get(path).cloned().unwrap_or_default();
    (top, children, unreadable)
}

/// Flat File Search: every music file below `path`, in one list, with no
/// folder rows. This is the original's "Flat File List" view, restored
/// under the name the person asked for.
fn scan_flat_rows(
    path: &Path,
    tx: &std::sync::mpsc::Sender<LoadEvent>,
) -> (Vec<MusicFile>, Vec<PathBuf>) {
    // First a plain metadata walk (fast, no tag reads), then the tag
    // reads in parallel, keeping the walk order.
    let mut slots: Vec<Option<MusicFile>> = Vec::new();
    let mut file_jobs: Vec<(usize, PathBuf)> = Vec::new();
    for e in walkdir::WalkDir::new(path).into_iter().flatten() {
        if !(e.file_type().is_file() && data::is_audio_file(e.path())) {
            continue;
        }
        let name_ok = e
            .path()
            .file_name()
            .and_then(|n| n.to_str())
            .map(|n| !n.starts_with('.'))
            .unwrap_or(false);
        if !name_ok {
            continue;
        }
        file_jobs.push((slots.len(), e.path().to_path_buf()));
        slots.push(None);
    }
    let total = file_jobs.len();
    let (rows, unreadable) = read_rows_parallel(slots, file_jobs, total, tx);
    (rows.into_iter().flatten().collect(), unreadable)
}

/// One level of rows below a folder, in display order: folder rows plus
/// audio files. Shared by row expansion, full expansion and row rebuild.
/// The folder expansion's child-row read, exposed for the env-gated
/// crash repro test.
pub fn read_child_rows_pub(path: &Path) -> Vec<MusicFile> {
    read_child_rows(path)
}

fn read_child_rows(path: &Path) -> Vec<MusicFile> {
    let mut rows = Vec::new();
    let Ok(rd) = std::fs::read_dir(path) else { return rows };
    let mut entries: Vec<_> = rd.flatten().collect();
    entries.sort_by_key(|e| e.file_name().to_string_lossy().to_lowercase());
    for e in entries {
        let p = e.path();
        let n = e.file_name().to_string_lossy().into_owned();
        if n.starts_with('.') { continue; }
        if p.is_dir() {
            if let Some(m) = data::read_folder_row(&p) { rows.push(m); }
        } else if data::is_audio_file(&p) {
            if let Some(m) = data::read_file(&p) { rows.push(m); }
        }
    }
    rows
}

pub struct App {
    pub files: Vec<MusicFile>,
    pub checked: Vec<bool>,
    pub focused: Option<usize>,
    pub selection_anchor: Option<usize>,
    pub folder: Option<PathBuf>,
    pub search_subfolders: bool,
    /// Flatten the recursive search into one list of music files, with no
    /// folder rows. Only meaningful while `search_subfolders` is on.
    pub flat_file_search: bool,
    pub view_mode: ViewMode,
    pub filter_field: usize,
    pub filter_text: String,
    pub filter_active: bool,
    /// "Hide Selected Files" from the Filters toolbar.
    pub hide_checked: bool,
    pub hide_extensions: bool,
    pub sort: Option<(SortColumn, bool)>,
    /// File list columns in display order (see ColumnState).
    pub columns: Vec<ColumnState>,
    /// The column whose header is being dragged to a new place.
    pub col_drag: Option<usize>,
    /// Expanded folder rows in the main list (path -> loaded children).
    pub expanded_rows: HashMap<PathBuf, Vec<MusicFile>>,

    pub active_tab: usize,
    pub show_tools_bar: bool,
    pub show_folders: bool,

    // Rename Files tab
    pub rename_mask: String,
    pub rename_case_enabled: bool,
    pub rename_case: usize,
    pub replace_spaces: bool,

    // Multi File Tag Editor tab
    pub multi_checked: Vec<(Field, bool)>,
    pub multi_values: TagFields,
    pub multi_case_enabled: bool,
    pub multi_case: usize,

    // Get Tags from File Name tab
    pub f2t_mask: String,
    pub f2t_case_enabled: bool,
    pub f2t_case: usize,
    pub replace_underscores: bool,

    /// The mask used by File / Edit File Name (F6) and File / Rename Folder
    /// (F7). It is kept across restarts, like the other masks.
    pub folder_mask: String,

    // Clipboard
    pub clip_tag: Option<TagFields>,

    // Folder tree
    pub expanded: HashMap<PathBuf, bool>,
    /// Cached child folders of each expanded tree node. Without this the
    /// tree re-read a thousand directories on every repaint, which made
    /// every click feel slow. Refresh clears it.
    pub folder_children: HashMap<PathBuf, Vec<PathBuf>>,
    /// Width chosen by dragging the folder panel; adding a location does
    /// not change it (the first-load and later states behave the same).
    pub folder_panel_width: f32,
    /// True after a folder is picked in the folder tree, until a file row
    /// is clicked. While it is set, typing a letter jumps the folder tree.
    pub tree_focus: bool,
    /// True after a file row is clicked, until a tree folder is picked.
    /// While it is set, typing a letter jumps the file list.
    pub list_focus: bool,
    /// Folder highlighted in the folder tree. Kept separate from `folder`
    /// so type-ahead can move the tree highlight without loading files.
    pub tree_selected: Option<PathBuf>,
    /// Folder row the tree should scroll into view on the next frame.
    pub tree_scroll_to: Option<PathBuf>,
    /// Row position in the visible list that the file list should scroll to.
    pub scroll_row: Option<usize>,
    /// File picked in Explorer/a file manager. The containing folder is
    /// loaded like normal, then these rows are checked and scrolled to.
    pub pending_select: Vec<PathBuf>,
    /// Folders added as tree roots. Adding a root NEVER reads its music:
    /// the person chooses a folder inside it to load, so a library of
    /// ~20,000 songs is not pulled into the editor just by adding a root.
    pub roots: Vec<PathBuf>,
    /// Locations the person removed from the tree in this session. They are
    /// kept so opening a folder inside one does not restore it as part of an
    /// ancestor chain.
    pub hidden_roots: Vec<PathBuf>,
    /// The address bar's text (above the file tree, like the original's
    /// Address toolbar): paste a location and press Enter or Go.
    pub address: String,

    // Undo
    pub undo_stack: Vec<UndoBatch>,

    // Status toast
    pub toast: Option<(String, Instant, bool)>,

    // Options
    pub remove_leading_zero_disc: bool,
    pub dont_add_leading_zero_track: bool,
    pub update_id3v1_if_exists: bool,

    // Dialogs
    pub dlg: ui_dialogs::Dialogs,

    /// The folder scan running in the background, if any.
    pub loading: Option<Loading>,

    /// Tag writes running in the background, if any.
    pub saving: Option<Saving>,
    /// Save batches waiting while another writes; applied in order.
    /// A row's expand toggle requested from inside the row-painting
    /// pass. Expanding or collapsing rebuilds the row list, and the
    /// paint pass keeps using indices captured before it - mutating
    /// mid-frame crashed the app (index out of bounds on collapse).
    /// The click queues the toggle by path; it is applied after the
    /// frame's row painting.
    pub pending_row_toggle: Option<PathBuf>,

    pending_saves: std::collections::VecDeque<PendingSave>,

    /// A folder expansion running in the background, if any.
    pub expanding: Option<Expanding>,

    /// The tools bar's fixed height: the tallest tab column seen (the
    /// Multi File Tag Editor), so switching tabs never shrinks the bar
    /// or shifts the main view.
    pub bar_h: f32,

    /// Every scanned folder's direct child rows, keyed by folder path:
    /// instant expansion and post-save folder re-aggregation.
    pub children_cache: HashMap<PathBuf, Vec<MusicFile>>,

    /// The folder `children_cache` belongs to, and whether it covers the
    /// whole subtree (a Search Subfolders scan or a Flat File scan). Both
    /// list views are arrangements of this one cache, so switching views
    /// is instant instead of a rescan.
    pub cache_folder: Option<PathBuf>,
    pub cache_full: bool,


    // Texture cache for cover art
    pub textures: HashMap<String, (egui::TextureHandle, std::time::Instant)>,

    // Screenshot mode
    pub shot: Option<crate::ShotState>,
}

impl App {
    /// Open the per-file Tag Editor window on the focused file (or all
    /// checked files when several are selected). When the selection is
    /// made of folder rows, the audio files inside those folders become
    /// the checked files of the Multi File Tag Editor.
    pub fn open_tag_editor(&mut self) {
        let dirs: Vec<PathBuf> = self
            .checked_indices()
            .into_iter()
            .filter(|i| self.files[*i].is_dir)
            .map(|i| self.files[i].path.clone())
            .collect();
        let gathered: Vec<MusicFile> = if dirs.is_empty() {
            Vec::new()
        } else {
            let mut gathered: Vec<MusicFile> = Vec::new();
            for dir in &dirs {
                for entry in walkdir::WalkDir::new(dir)
                    .max_depth(4)
                    .into_iter()
                    .filter_map(|e| e.ok())
                {
                    let p = entry.path();
                    if p.is_file() && data::is_audio_file(p) {
                        if let Some(m) = data::read_file(p) {
                            gathered.push(m);
                        }
                    }
                }
            }
            // The folder tick is consumed: the editor now holds its
            // files directly, and the visible list is left alone
            // (appending the gather duplicated every album in the list).
            for i in 0..self.checked.len() {
                if self.files[i].is_dir {
                    self.checked[i] = false;
                }
            }
            if gathered.is_empty() {
                self.warn("The selected folder(s) contain no music files.");
            }
            gathered
        };
        let ed = if gathered.is_empty() {
            crate::ui_tageditor::TagEditor::open(self)
        } else {
            crate::ui_tageditor::TagEditor::open_gathered(self, gathered)
        };
        self.dlg.tag_editor = Some(ed);
    }

    /// Open the Tag Editor for the focused file only. The original's
    /// actFile_EditFileTag (F5, handler 0xca6908) always creates one
    /// editor in single-file mode (the multi flag at form+0x7c1 is
    /// cleared), and the person confirmed the same for a double click:
    /// "double clicking a song opens the Tag Editor" — the clicked song
    /// is edited even when other files are checked.
    pub fn open_tag_editor_focused(&mut self) {
        let ed = crate::ui_tageditor::TagEditor::open_focused(self);
        self.dlg.tag_editor = Some(ed);
    }

    pub fn new() -> Self {
        let (rename_mask, f2t_mask, folder_mask, saved_masks) = load_masks().unwrap_or_else(|| {
            (
                DEFAULT_FILE_MASK.into(),
                DEFAULT_FILE_MASK.into(),
                DEFAULT_FOLDER_MASK.into(),
                Vec::new(),
            )
        });
        let mut dlg = ui_dialogs::Dialogs::default();
        dlg.saved_masks = saved_masks;
        let files: Vec<MusicFile> = Vec::new();
        let checked = vec![false; files.len()];
        App {
            files,
            checked,
            focused: None,
            selection_anchor: None,
            folder: None,
            search_subfolders: false,
            flat_file_search: false,
            view_mode: ViewMode::All,
            filter_field: 0,
            filter_text: String::new(),
            filter_active: false,
            hide_checked: false,
            hide_extensions: false,
            sort: None,
            columns: load_columns(),
            col_drag: None,
            expanded_rows: HashMap::new(),
            active_tab: 0,
            show_tools_bar: true,
            show_folders: true,
            rename_mask,
            rename_case_enabled: false,
            rename_case: 0,
            replace_spaces: false,
            // One activation tick box per field, all off on first open.
            // The box is the only way to include a field when saving.
            multi_checked: [
                Field::Title,
                Field::Artist,
                Field::Album,
                Field::Year,
                Field::Genre,
                Field::Comment,
            ]
            .iter()
            .map(|f| (*f, false))
            .collect(),
            multi_values: TagFields::default(),
            multi_case_enabled: false,
            multi_case: 0,
            // The original's file-to-tag default was "%1-%2" (FormCreate
            // sub_c944fc), but both file-name tools now start with the
            // requested "%6 - %1 - %2" mask.
            f2t_mask,
            f2t_case_enabled: false,
            f2t_case: 0,
            replace_underscores: true,
            folder_mask,
            clip_tag: None,
            expanded: HashMap::new(),
            folder_children: HashMap::new(),
            folder_panel_width: 300.0,
            tree_focus: false,
            list_focus: false,
            tree_selected: None,
            tree_scroll_to: None,
            scroll_row: None,
            pending_select: Vec::new(),
            roots: load_roots(),
            hidden_roots: Vec::new(),
            address: String::new(),
            undo_stack: Vec::new(),
            toast: None,
            remove_leading_zero_disc: false,
            dont_add_leading_zero_track: false,
            update_id3v1_if_exists: true,
            dlg,
            loading: None,
            saving: None,
            pending_saves: std::collections::VecDeque::new(),
            pending_row_toggle: None,
            expanding: None,
            bar_h: crate::ui_tabs::DEFAULT_BAR_H,
            children_cache: HashMap::new(),
            cache_folder: None,
            cache_full: false,
            textures: HashMap::new(),
            shot: None,
        }
    }

    /// Write the masks to masks.txt whenever they differ from the last write.
    pub fn persist_masks(&mut self) {
        let key = format!(
            "{}\n{}\n{}\n{}",
            self.rename_mask,
            self.f2t_mask,
            self.folder_mask,
            self.dlg.saved_masks.join("\n")
        );
        if key != self.dlg.masks_saved {
            save_masks(
                &self.rename_mask,
                &self.f2t_mask,
                &self.folder_mask,
                &self.dlg.saved_masks,
            );
            self.dlg.masks_saved = key;
        }
    }

    pub fn say(&mut self, msg: impl Into<String>) {
        self.toast = Some((msg.into(), Instant::now(), false));
    }

    pub fn warn(&mut self, msg: impl Into<String>) {
        self.toast = Some((msg.into(), Instant::now(), true));
    }

    pub fn checked_indices(&self) -> Vec<usize> {
        self.checked
            .iter()
            .enumerate()
            .filter(|(_, c)| **c)
            .map(|(i, _)| i)
            .collect()
    }

    pub fn selected_file_indices(&self) -> Vec<usize> {
        self.checked_indices().into_iter().filter(|i| !self.files[*i].is_dir).collect()
    }

    pub fn select_all_visible(&mut self) {
        let rows = self.visible_rows();
        for c in &mut self.checked {
            *c = false;
        }
        for i in rows {
            self.checked[i] = true;
        }
        self.selection_anchor = self.focused;
    }

    pub fn select_range(&mut self, target: usize) {
        let rows = self.visible_rows();
        let anchor = self.selection_anchor.or(self.focused).unwrap_or(target);
        let Some(a_pos) = rows.iter().position(|r| *r == anchor) else {
            self.checked[target] = true;
            self.selection_anchor = Some(target);
            self.focused = Some(target);
            return;
        };
        let Some(t_pos) = rows.iter().position(|r| *r == target) else { return; };
        let (lo, hi) = if a_pos <= t_pos { (a_pos, t_pos) } else { (t_pos, a_pos) };
        for c in &mut self.checked { *c = false; }
        for r in &rows[lo..=hi] { self.checked[*r] = true; }
        self.focused = Some(target);
    }

    /// Select the next visible file whose name starts with `letter`,
    /// searching after the focused row and wrapping around.
    pub fn jump_to_letter(&mut self, letter: char) {
        let rows = self.visible_rows();
        if rows.is_empty() {
            return;
        }
        let start = self
            .focused
            .and_then(|f| rows.iter().position(|r| *r == f))
            .map(|p| p + 1)
            .unwrap_or(0);
        let letter = letter.to_lowercase().next().unwrap_or(letter);
        let found = (0..rows.len())
            .map(|k| (start + k) % rows.len())
            .find(|p| {
                self.files[rows[*p]]
                    .name
                    .chars()
                    .next()
                    .map(|c| c.to_lowercase().next().unwrap_or(c) == letter)
                    .unwrap_or(false)
            });
        if let Some(pos) = found {
            let i = rows[pos];
            for c in &mut self.checked {
                *c = false;
            }
            self.checked[i] = true;
            self.focused = Some(i);
            self.selection_anchor = Some(i);
            self.scroll_row = Some(pos);
        }
    }

    /// Child folders shown under `path` in the left tree, in display order.
    /// The same cache the tree uses is reused so type-ahead does not re-read
    /// a thousand directories on every keystroke.
    pub fn tree_children(&self, path: &Path) -> Vec<PathBuf> {
        if let Some(saved) = self.folder_children.get(path) {
            return saved.clone();
        }
        if let Some(places) = crate::places::children(path) {
            return places;
        }
        let mut children: Vec<PathBuf> = Vec::new();
        if let Ok(rd) = std::fs::read_dir(path) {
            for e in rd.flatten() {
                let p = e.path();
                if p.is_dir() {
                    let n = e.file_name().to_string_lossy().into_owned();
                    if !n.starts_with('.') {
                        children.push(p);
                    }
                }
            }
        }
        // Case-insensitive ordering, so lowercase artist names sit at
        // their alphabetical letter instead of after the uppercase ones.
        children.sort_by_key(|p| {
            p.file_name().map(|n| n.to_string_lossy().to_lowercase())
        });
        children
    }

    /// Type-ahead for the folder tree: move the tree highlight to the next
    /// sibling whose name starts with `letter`, wrapping around. This only
    /// moves the selection — it deliberately does not load any music.
    pub fn jump_tree_letter(&mut self, letter: char) {
        let current = self
            .tree_selected
            .as_deref()
            .or_else(|| self.folder.as_deref());
        let mut roots = self.roots.clone();
        roots.extend(crate::places::initial_roots());
        roots.sort_by_key(|r| {
            r.file_name().map(|n| n.to_string_lossy().to_lowercase())
        });
        roots.dedup();
        let siblings = match current {
            None => roots,
            Some(p) if roots.iter().any(|r| r.as_path() == p) => self.tree_children(p),
            Some(p) => self.tree_children(p.parent().unwrap_or(p)),
        };
        if siblings.is_empty() {
            return;
        }
        let start = current
            .and_then(|p| siblings.iter().position(|s| s.as_path() == p))
            .map(|i| i + 1)
            .unwrap_or(0);
        let letter = letter.to_lowercase().next().unwrap_or(letter);
        let found = (0..siblings.len())
            .map(|k| (start + k) % siblings.len())
            .find(|p| {
                let sibling = &siblings[*p];
                let fallback = sibling
                    .file_name()
                    .map(|n| n.to_string_lossy().into_owned())
                    .unwrap_or_else(|| sibling.display().to_string());
                crate::places::display_name(sibling, fallback)
                    .chars()
                    .next()
                    .map(|c| c.to_lowercase().next().unwrap_or(c) == letter)
                    .unwrap_or(false)
            });
        if let Some(pos) = found {
            let path = siblings[pos].clone();
            // Make sure the row is drawn before asking the panel to scroll.
            let parent = path.parent().unwrap_or(path.as_path());
            self.expanded.insert(parent.to_path_buf(), true);
            self.tree_selected = Some(path.clone());
            self.tree_scroll_to = Some(path);
            self.tree_focus = true;
        }
    }

    pub fn toggle_row_check(&mut self, i: usize) {
        self.checked[i] = !self.checked[i];
        self.focused = Some(i);
        self.selection_anchor = Some(i);
    }

    pub fn queue_row_toggle(&mut self, i: usize) {
        if let Some(f) = self.files.get(i) {
            if f.is_dir {
                self.pending_row_toggle = Some(f.path.clone());
            }
        }
    }

    pub fn apply_pending_row_toggle(&mut self) {
        let Some(path) = self.pending_row_toggle.take() else { return };
        if let Some(i) = self
            .files
            .iter()
            .position(|f| f.is_dir && f.path == path)
        {
            self.toggle_row_expand(i);
        }
    }

    pub fn toggle_row_expand(&mut self, i: usize) {        let path = self.files[i].path.clone();
        if !self.files[i].is_dir { return; }
        // An expansion of this folder is already running; clicking again
        // would queue a duplicate read.
        if self
            .expanding
            .as_ref()
            .map(|e| e.folder == path)
            .unwrap_or(false)
        {
            return;
        }
        if self.expanded_rows.contains_key(&path) {
            let remove: Vec<PathBuf> = self.expanded_rows.keys().filter(|k| k.starts_with(&path) && **k != path).cloned().collect();
            for k in remove { self.expanded_rows.remove(&k); }
            self.expanded_rows.remove(&path);
            self.rebuild_rows_from_folder();
            return;
        }
        // The scan cached every folder's children: instant expansion.
        if let Some(children) = self.children_cache.get(&path).cloned() {
            self.expanded_rows.insert(path, children);
            self.rebuild_rows_from_folder();
            return;
        }
        // Expansion reads every subfolder's files (a folder with many
        // subfolders takes tens of seconds) - run it on a worker thread
        // and apply the rows when they arrive.
        if self.expanding.is_some() {
            return;
        }
        let (tx, rx) = std::sync::mpsc::channel();
        let folder = path.clone();
        std::thread::spawn(move || {
            let children = read_child_rows(&folder);
            // The expanded folder's own row re-aggregates from its
            // children, so an artist whose albums share a genre shows it
            // at the artist level (the original's folder view).
            let folder_row = data::aggregate_folder_row(&folder, &children);
            let _ = tx.send((children, folder_row));
        });
        self.expanding = Some(Expanding { folder: path, rx });
    }

    /// Re-aggregates a folder row from the scan's cached children, then
    /// propagates upward: the changed album row updates the artist row,
    /// which updates the loaded folder's own entry, and so on.
    fn recompute_folder_row(&mut self, folder: &Path) {
        let Some(children) = self.children_cache.get(folder).cloned() else {
            return;
        };
        let Some(mut row) = data::aggregate_folder_row(folder, &children) else {
            return;
        };
        // Update the visible row (if the folder row is on screen).
        if let Some(i) = self
            .files
            .iter()
            .position(|f| f.is_dir && f.path == row.path)
        {
            self.files[i] = row.clone();
        }
        // Keep the scan's cache entry for this folder in sync, and let the
        // parent folder re-aggregate from it.
        self.cache_replace_folder(&row);
        if let Some(parent) = folder.parent().map(|p| p.to_path_buf()) {
            if self.children_cache.contains_key(&parent) {
                self.recompute_folder_row(&parent);
            }
        }
    }

    /// Replaces a folder's row in its parent's cached children list.
    fn cache_replace_folder(&mut self, row: &MusicFile) {
        if let Some(parent) = row.path.parent().map(|p| p.to_path_buf()) {
            if let Some(children) = self.children_cache.get_mut(&parent) {
                if let Some(slot) = children.iter_mut().find(|c| c.path == row.path) {
                    *slot = row.clone();
                }
            }
        }
    }

    /// Apply finished background folder expansions (called every frame).
    pub fn poll_expanding(&mut self) {
        let Some(mut exp) = self.expanding.take() else { return };
        match exp.rx.try_recv() {
            Ok((children, folder_row)) => {
                self.expanded_rows.insert(exp.folder.clone(), children);
                self.rebuild_rows_from_folder();
                if let Some(row) = folder_row {
                    if let Some(i) = self
                        .files
                        .iter()
                        .position(|f| f.is_dir && f.path == row.path)
                    {
                        self.files[i] = row;
                    }
                }
                // The worker drops its sender after the one event; the
                // expansion is complete.
                self.expanding = None;
            }
            Err(std::sync::mpsc::TryRecvError::Empty) => {
                self.expanding = Some(exp);
            }
            Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                self.expanding = None;
            }
        }
    }

    fn rebuild_rows_from_folder(&mut self) {
        let Some(folder) = self.folder.clone() else { return };
        // The scan's per-folder cache is the single source of truth (saves
        // keep it current through recompute_folder_row), so a collapse and
        // re-expand cannot resurrect pre-save values: the top-level rows
        // are its entry for the loaded folder, and the tree descends into
        // the cache entries of expanded folders (falling back to rows
        // read on demand for folders the scan did not reach).
        fn collect(
            path: &Path,
            expanded: &HashMap<PathBuf, Vec<MusicFile>>,
            cache: &HashMap<PathBuf, Vec<MusicFile>>,
            out: &mut Vec<MusicFile>,
        ) {
            let Some(children) = cache.get(path).or_else(|| expanded.get(path)) else {
                return;
            };
            for c in children {
                let p = c.path.clone();
                let is_dir = c.is_dir;
                out.push(c.clone());
                if is_dir && expanded.contains_key(&p) {
                    collect(&p, expanded, cache, out);
                }
            }
        }
        let mut rows = Vec::new();
        collect(&folder, &self.expanded_rows, &self.children_cache, &mut rows);
        // A row must appear once, wherever its list came from.
        let mut seen = std::collections::BTreeSet::new();
        rows.retain(|f| seen.insert(f.path.clone()));
        #[cfg(test)]
        if std::env::var_os("TAGRENAME_REBUILD_DEBUG").is_some() {
            println!(
                "REBUILD: folder={} expanded={} cache={} rows={} files={}",
                folder.display(),
                self.expanded_rows.len(),
                self.children_cache.len(),
                rows.len(),
                self.files.len()
            );
        }
        if rows.is_empty() && self.children_cache.is_empty() && self.expanded_rows.is_empty() {
            // No cache for this view (the flat scan keeps none): leave
            // the current list alone.
            return;
        }
        let old_paths: Vec<PathBuf> = self.files.iter().map(|f| f.path.clone()).collect();
        let checked_paths: Vec<PathBuf> = self.checked.iter().enumerate().filter(|(_,c)| **c).filter_map(|(i,_)| old_paths.get(i).cloned()).collect();
        let focused_path = self.focused.and_then(|i| old_paths.get(i).cloned());
        self.files = rows;
        self.checked = self.files.iter().map(|f| checked_paths.contains(&f.path)).collect();
        self.focused = focused_path.and_then(|p| self.files.iter().position(|f| f.path == p)).or(if self.files.is_empty(){None}else{Some(0)});
        self.selection_anchor = self.focused;
    }

    /// Populate the main list's expansion cache for every folder below the
    /// current folder, then rebuild the rows once. The left folder tree has
    /// its own state and is intentionally untouched.
    pub fn expand_all_rows(&mut self) {
        let Some(root) = self.folder.clone() else { return };
        fn walk(path: &Path, map: &mut HashMap<PathBuf, Vec<MusicFile>>, depth: usize) {
            if depth > 64 { return; }
            let children = read_child_rows(path);
            let dirs: Vec<PathBuf> = children
                .iter()
                .filter(|c| c.is_dir)
                .map(|c| c.path.clone())
                .collect();
            map.insert(path.to_path_buf(), children);
            for dir in dirs {
                walk(&dir, map, depth + 1);
            }
        }
        let mut map = HashMap::new();
        walk(&root, &mut map, 0);
        self.expanded_rows = map;
        self.rebuild_rows_from_folder();
        self.say("All folders expanded.");
    }

    pub fn collapse_all_rows(&mut self) {
        self.expanded_rows.clear();
        self.rebuild_rows_from_folder();
        self.say("All folders collapsed.");
    }

    /// Add a folder as a root of the folder tree only. This deliberately
    /// does not scan the folder or touch the file list: a root such as
    /// /mnt/pool/Music/Music holds ~20,000 songs in artist subfolders,
    /// and the person asked to add it as a root first, then choose a
    /// folder inside it to load.
    pub fn add_root(&mut self, path: &Path) {
        if !path.is_dir() {
            self.warn(format!("Cannot add \"{}\" — it is not a folder.", path.display()));
            return;
        }
        if !self.roots.iter().any(|p| p == path) {
            self.roots.push(path.to_path_buf());
            save_roots(&self.roots);
        }
        self.hidden_roots.retain(|p| p != path);
        // Adding a location shows the new root only. It must not expand
        // the tree or change the panel width: the person reported that
        // the tree jumped to a fixed size as soon as a root was added.
        self.expanded.entry(path.to_path_buf()).or_insert(false);
        self.folder_children.remove(path);
        self.say(format!(
            "Added {} as a folder root. Select a folder inside it to load music.",
            path.display()
        ));
    }

    /// Remove a folder that was added to the tree by hand. Default roots and
    /// shell places are not in `roots`, so they cannot be removed here.
    pub fn remove_root(&mut self, path: &Path) {
        let Some(pos) = self.roots.iter().position(|p| p.as_path() == path) else {
            return;
        };
        let removed = self.roots.remove(pos);
        save_roots(&self.roots);
        self.hidden_roots.push(removed.clone());
        self.expanded.remove(&removed);
        self.folder_children.remove(&removed);
        if self
            .tree_selected
            .as_deref()
            .is_some_and(|p| p.starts_with(&removed))
        {
            self.tree_selected = None;
        }
        self.say(format!("Removed {} from the folder tree.", removed.display()));
    }

    /// Handle paths passed on the command line by a shell "Open with" menu.
    /// A folder is loaded as usual. A music file loads its whole containing
    /// folder, so the file list looks exactly as it does when the folder was
    /// opened directly, then highlights the file that was clicked.
    pub fn open_launch_paths(&mut self, paths: &[PathBuf]) {
        // Debug/power-user preset: TAGRENAME_SEARCH_SUBFOLDERS=1 enables the
        // checkbox before the launch folder loads, reproducing the
        // search-subfolders flow from the first frames.
        if std::env::var_os("TAGRENAME_SEARCH_SUBFOLDERS").is_some_and(|v| v == "1") {
            self.search_subfolders = true;
        }
        let Some(first) = paths.first() else { return };
        if first.is_dir() {
            self.load_folder(first);
            return;
        }
        let parent = first
            .parent()
            .filter(|p| !p.as_os_str().is_empty())
            .map(Path::to_path_buf)
            .unwrap_or_else(|| std::env::current_dir().unwrap_or_default());
        if parent.as_os_str().is_empty() {
            self.warn(format!("Cannot find the folder containing {}.", first.display()));
            return;
        }
        self.load_folder(&parent);
        self.pending_select.extend(paths.iter().filter(|p| !p.is_dir()).cloned());
    }

    /// Open a folder: the scan runs in a background thread (a big
    /// library would otherwise freeze the window for the whole read)
    /// and `poll_loading` applies the results as they arrive. With
    /// Search Subfolders off, only this folder's OWN files are read and
    /// its child folders are not listed at all.
    pub fn load_folder(&mut self, path: &Path) {
        // A Windows shell place is a virtual tree node, not a folder that can
        // be scanned. Ignore attempts from the address bar or type-ahead.
        if crate::places::is_place(path) {
            self.tree_selected = Some(path.to_path_buf());
            return;
        }
        // A running expansion would apply rows into the new list; drop it.
        self.expanding = None;
        // A scan for a different folder invalidates the cached tree.
        if self.cache_folder.as_deref() != Some(path) {
            self.children_cache.clear();
            self.cache_full = false;
        }
        // The tick box is captured now so a later click cannot change
        // the rules halfway through a background scan.
        let include_subfolders = self.search_subfolders;
        let flat = self.flat_file_search;
        let (tx, rx) = std::sync::mpsc::channel();
        let scan_path = path.to_path_buf();
        std::thread::spawn(move || {
            let (rows, children, unreadable) = if include_subfolders && flat {
                let (rows, unreadable) = scan_flat_rows(&scan_path, &tx);
                (rows, HashMap::new(), unreadable)
            } else {
                scan_folder_rows(&scan_path, include_subfolders, &tx)
            };
            let _ = tx.send(LoadEvent::Done { rows, children, unreadable });
        });
        self.files.clear();
        self.checked.clear();
        self.focused = None;
        self.selection_anchor = None;
        self.pending_select.clear();
        self.folder = Some(path.to_path_buf());
        self.tree_selected = Some(path.to_path_buf());
        self.address = path.display().to_string();
        self.undo_stack.clear();
        self.expanded_rows.clear();
        self.loading = Some(Loading { folder: path.to_path_buf(), sub: include_subfolders, seen: 0, total: 0, stuck: None, flat, rx });
        self.say(format!("Reading {}...", path.display()));
    }

    /// Apply background-scan progress and results (called every frame).
    pub fn poll_loading(&mut self) {
        let Some(mut loading) = self.loading.take() else { return };
        loop {
            match loading.rx.try_recv() {
                Ok(LoadEvent::Progress { done, total, stuck }) => {
                    loading.seen = done;
                    loading.total = total;
                    loading.stuck = stuck;
                }
                Ok(LoadEvent::Done { rows, children, unreadable }) => {
                    let flat = loading.flat;
                    self.finish_load(loading.folder.clone(), loading.sub, flat, rows, children, unreadable);
                    return;
                }
                Err(std::sync::mpsc::TryRecvError::Empty) => {
                    self.loading = Some(loading);
                    return;
                }
                Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                    // The scan was replaced or cancelled; nothing to apply.
                    return;
                }
            }
        }
    }

    /// Queue tag writes for the given rows on a worker thread. `done`
    /// builds the status message from the number of files whose writes
    /// succeeded; errors are collected and shown as one warning.
    ///
    /// While a save is running further save commands are ignored (the
    /// writes of a second job would race the first on the same files).
    pub fn start_save(
        &mut self,
        label: impl Into<String>,
        jobs: Vec<SaveJob>,
        done: impl Fn(usize) -> String + Send + 'static,
    ) {
        let name: String = label.into();
        if self.saving.is_some() {
            // Writes are serialized; a second batch queues and starts
            // when the running one finishes, so editing while a save
            // streams just works (in order, by path).
            self.say(format!("Queued: {name} starts when the current save finishes."));
            self.pending_saves.push_back(PendingSave {
                label: name,
                jobs,
                done: Box::new(done),
            });
            return;
        }
        if jobs.is_empty() {
            return;
        }
        let (tx, rx) = std::sync::mpsc::channel();
        std::thread::spawn(move || {
            let mut saved = 0usize;
            let mut errors: Vec<String> = Vec::new();
            for job in &jobs {
                let mut ok = true;
                for op in &job.ops {
                    let result = match op {
                        FileWrite::SaveFields { fields, checked } => {
                            data::save_fields(&job.path, fields, checked)
                        }
                        FileWrite::SetCover(bytes) => data::set_cover(&job.path, bytes.clone()),
                        FileWrite::RemoveCover => data::remove_cover(&job.path),
                        FileWrite::RemoveTags => data::remove_tags(&job.path),
                    };
                    if let Err(e) = result {
                        errors.push(e);
                        ok = false;
                    }
                }
                if ok {
                    saved += 1;
                }
                if let Some(file) = data::read_file_opts(&job.path, job.keep_cover) {
                    let _ = tx.send(SaveEvent::Reloaded {
                        path: job.path.clone(),
                        file,
                    });
                }
            }
            if saved > 0 {
                let _ = tx.send(SaveEvent::Say(done(saved)));
            }
            if !errors.is_empty() {
                let _ = tx.send(SaveEvent::Warn(errors.join("\n")));
            }
            // The album (folder) rows above the changed files aggregate
            // their tracks' fields; re-read them so the list shows the
            // new values instead of stale aggregates.
            let mut folders: Vec<PathBuf> = jobs
                .iter()
                .filter_map(|job| job.path.parent().map(|p| p.to_path_buf()))
                .collect();
            folders.sort();
            folders.dedup();
            for folder in folders {
                if let Some(row) = data::read_folder_row(&folder) {
                    let _ = tx.send(SaveEvent::FolderRow(row));
                }
            }
        });
        self.saving = Some(Saving { label: name, rx });
    }

    /// Apply finished background tag writes (called every frame).
    pub fn poll_saving(&mut self) {
        // Idle? Start queued batches (skipping any that have no work).
        while self.saving.is_none() {
            match self.pending_saves.pop_front() {
                Some(next) => self.start_save(next.label, next.jobs, move |n| (next.done)(n)),
                None => break,
            }
        }
        let Some(mut saving) = self.saving.take() else { return };
        loop {
            match saving.rx.try_recv() {
                Ok(SaveEvent::Reloaded { path, file, .. }) => {
                    // The write is matched to its row by path: the row
                    // list may have rebuilt while the writes ran, and an
                    // index captured then can point at another row now.
                    if let Some(i) = self.files.iter().position(|f| f.path == path) {
                        self.files[i] = file.clone();
                    }
                    // Keep the scan's per-folder children cache in sync so
                    // the folder rows re-aggregate from current data.
                    if let Some(parent) = path.parent().map(|p| p.to_path_buf()) {
                        if let Some(children) = self.children_cache.get_mut(&parent) {
                            if let Some(slot) =
                                children.iter_mut().find(|c| c.path == path)
                            {
                                *slot = file.clone();
                            }
                        }
                    }
                    // The album row above the file re-aggregates, then the
                    // artist row above that, up to the loaded folder.
                    let folder = path.parent().map(|p| p.to_path_buf());
                    if let Some(folder) = folder {
                        self.recompute_folder_row(&folder);
                    }
                }
                Ok(SaveEvent::FolderRow(row)) => {
                    if let Some(i) = self
                        .files
                        .iter()
                        .position(|f| f.is_dir && f.path == row.path)
                    {
                        self.files[i] = row.clone();
                    }
                    // Write the fresh folder row into the scan's cache and
                    // re-aggregate the chain above it (the artist row, and
                    // so on up to the loaded folder).
                    self.cache_replace_folder(&row);
                    if let Some(parent) = row.path.parent().map(|p| p.to_path_buf()) {
                        if self.children_cache.contains_key(&parent) {
                            self.recompute_folder_row(&parent);
                        }
                    }
                }
                Ok(SaveEvent::Say(msg)) => self.say(msg),
                Ok(SaveEvent::Warn(msg)) => self.warn(msg),
                Err(std::sync::mpsc::TryRecvError::Empty) => {
                    self.saving = Some(saving);
                    return;
                }
                Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                    // The worker finished; nothing left to apply. If the
                    // row list ended up with duplicate rows (a rebuild
                    // racing the writes), repair it from the cache.
                    let mut seen = std::collections::BTreeSet::new();
                    if self.files.iter().any(|f| !seen.insert(f.path.clone())) {
                        if self.flat_file_search {
                            self.show_flat_rows();
                        } else {
                            self.rebuild_rows_from_folder();
                        }
                    }
                    // The edit consumed the selection: clear the ticks
                    // so no later operation silently includes them.
                    self.checked = vec![false; self.files.len()];
                    // The next queued batch starts now (in order; empty
                    // batches are skipped, so the queue cannot stall).
                    while self.saving.is_none() {
                        match self.pending_saves.pop_front() {
                            Some(next) => {
                                self.start_save(next.label, next.jobs, move |n| (next.done)(n))
                            }
                            None => break,
                        }
                    }
                    return;
                }
            }
        }
    }

    fn finish_load(
        &mut self,
        folder: PathBuf,
        sub: bool,
        flat: bool,
        mut files: Vec<MusicFile>,
        children: HashMap<PathBuf, Vec<MusicFile>>,
        unreadable: Vec<PathBuf>,
    ) {
        files.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));
        // The per-folder child rows power instant expansion, view swaps
        // and the post-save folder re-aggregation. A flat scan produced
        // plain file rows: derive the folder tree from them so both
        // views stay available without a rescan.
        if flat {
            self.children_cache = derive_tree_cache(&files, &folder);
            self.cache_full = true;
        } else {
            self.children_cache = children;
            self.cache_full = sub;
        }
        self.cache_folder = Some(folder.clone());
        self.files = files;
        self.checked = vec![false; self.files.len()];
        self.focused = if self.files.is_empty() { None } else { Some(0) };
        self.selection_anchor = self.focused;
        if !unreadable.is_empty() {
            let names: Vec<String> = unreadable
                .iter()
                .take(3)
                .map(|p| p.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default())
                .collect();
            self.warn(format!(
                "{} file(s) could not be read (the disk stopped responding) and were skipped: {}{}. The disk may be failing — check its SMART health.",
                unreadable.len(),
                names.join(", "),
                if unreadable.len() > 3 { " …" } else { "" }
            ));
        }
        // A file picked in Explorer/the file manager is selected after its
        // folder has loaded, without hiding the other files in that folder.
        let picked = std::mem::take(&mut self.pending_select);
        if !picked.is_empty() {
            let mut first = None;
            for (i, f) in self.files.iter().enumerate() {
                if picked.iter().any(|p| p == &f.path) {
                    self.checked[i] = true;
                    if first.is_none() {
                        first = Some(i);
                    }
                }
            }
            if let Some(i) = first {
                self.focused = Some(i);
                self.selection_anchor = Some(i);
                self.scroll_row = Some(i);
            }
        }
        self.folder = Some(folder.clone());
        self.address = folder.display().to_string();
        self.undo_stack.clear();
        if self.files.is_empty() {
            if sub {
                self.warn(format!("No subfolders or music files in {}", folder.display()));
            } else {
                self.say(format!(
                    "No music files directly in {}. Tick Search Subfolders to list its folders.",
                    folder.display()
                ));
            }
        } else {
            self.say(format!("Read {} files...", self.files.len()));
        }
    }

    /// The Flat File Search tick was changed: swap to the other view
    /// instantly when the last scan's data covers it, otherwise scan.
    /// A running scan is abandoned first — dropping it stops its
    /// workers, so unticking really does stop the scan.
    pub fn apply_flat_toggle(&mut self, folder: &Path) {
        self.loading = None;
        self.expanding = None;
        let usable =
            self.cache_folder.as_deref() == Some(folder) && self.cache_full;
        if !usable {
            self.load_folder(folder);
            return;
        }
        if self.flat_file_search {
            self.show_flat_rows();
        } else {
            self.show_tree_rows();
        }
    }

    /// The Search Subfolders tick was changed: same instant-swap rules
    /// as the flat toggle. Ticking it needs a subtree scan; unticking it
    /// always has the data (the cache's top level is the one-level view).
    pub fn apply_subfolders_toggle(&mut self, folder: &Path) {
        self.loading = None;
        self.expanding = None;
        let folder_ok = self.cache_folder.as_deref() == Some(folder);
        if self.search_subfolders {
            if folder_ok && self.cache_full {
                self.show_tree_rows();
            } else {
                self.load_folder(folder);
            }
        } else if folder_ok && !self.children_cache.is_empty() {
            self.show_one_level();
        } else {
            self.load_folder(folder);
        }
    }

    /// Remaps the ticked and focused rows onto a new row list by path,
    /// so ticks survive a view swap.
    fn rechecked_after_rows(
        &mut self,
        old_files: &[MusicFile],
        old_checked: &[bool],
        old_focused: Option<usize>,
    ) {
        let old_paths: Vec<PathBuf> = old_files.iter().map(|f| f.path.clone()).collect();
        let checked_paths: Vec<PathBuf> = old_checked
            .iter()
            .enumerate()
            .filter(|(_, c)| **c)
            .filter_map(|(i, _)| old_paths.get(i).cloned())
            .collect();
        let focused_path = old_focused.and_then(|i| old_paths.get(i).cloned());
        self.checked = self.files.iter().map(|f| checked_paths.contains(&f.path)).collect();
        self.focused = focused_path
            .and_then(|p| self.files.iter().position(|f| f.path == p))
            .or(if self.files.is_empty() { None } else { Some(0) });
        self.selection_anchor = self.focused;
    }

    /// Flat view: every music file under the loaded folder, from the
    /// scan's cache — no re-reading.
    fn show_flat_rows(&mut self) {
        let old_files = std::mem::take(&mut self.files);
        let old_checked = std::mem::take(&mut self.checked);
        let old_focused = self.focused;
        let mut seen = std::collections::BTreeSet::new();
        let mut rows: Vec<MusicFile> = Vec::new();
        for children in self.children_cache.values() {
            for c in children {
                if !c.is_dir && seen.insert(c.path.clone()) {
                    rows.push(c.clone());
                }
            }
        }
        rows.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));
        self.files = rows;
        self.rechecked_after_rows(&old_files, &old_checked, old_focused);
        self.say(format!(
            "Flat view: {} files from the last scan (no rescan).",
            self.files.len()
        ));
    }

    /// Tree view: rebuild the folder rows from the scan's cache.
    fn show_tree_rows(&mut self) {
        self.expanded_rows.clear();
        self.rebuild_rows_from_folder();
        self.say("Folder view from the last scan (no rescan).");
    }

    /// One-level view (Search Subfolders off): the cache's top rows.
    fn show_one_level(&mut self) {
        let old_files = std::mem::take(&mut self.files);
        let old_checked = std::mem::take(&mut self.checked);
        let old_focused = self.focused;
        let Some(folder) = self.folder.clone() else { return };
        let rows = self
            .children_cache
            .get(&folder)
            .cloned()
            .unwrap_or_default();
        self.files = rows;
        self.expanded_rows.clear();
        self.rechecked_after_rows(&old_files, &old_checked, old_focused);
        self.say("One-level view from the last scan (no rescan).");
    }

    /// Resolve the folder typed into the address bar. `~` expands to the
    /// home folder. A path that does not exist (or is outside what the
    /// app is allowed to see) gets a clear message instead of silence.
    fn address_path(&mut self) -> Option<PathBuf> {
        let raw = self.address.trim().to_string();
        if raw.is_empty() {
            return None;
        }
        let path = if let Some(rest) = raw.strip_prefix('~') {
            match std::env::var_os("HOME") {
                Some(home) => PathBuf::from(home).join(rest.trim_start_matches('/')),
                None => PathBuf::from(&raw),
            }
        } else {
            PathBuf::from(&raw)
        };
        if path.is_dir() {
            Some(path)
        } else {
            self.warn(format!(
                "Cannot open \"{}\".\nThe folder does not exist, or it is outside the folders this app is allowed to see.\n\
                 (A mounted drive beyond your home, like /mnt/pool, appears after Craft Anything itself is restarted:\n\
                 save your work, quit it completely — including any tray icon — and start it again.)",
                raw
            ));
            None
        }
    }

    /// Go moves the folder tree to the pasted location: it adds the
    /// folder as a root, expands it and makes it the current tree
    /// selection, but does not read any music into the main list.
    pub fn open_address(&mut self) {
        if let Some(path) = self.address_path() {
            self.add_root(&path);
            for a in path.ancestors() {
                self.expanded.insert(a.to_path_buf(), true);
            }
            self.expanded.insert(path.clone(), true);
            self.say(format!("Moved the folder tree to {}. Press Open to list this folder.", path.display()));
        }
    }

    /// Open reads the typed folder itself (never its whole subtree).
    pub fn load_address(&mut self) {
        if let Some(path) = self.address_path() {
            self.load_folder(&path);
        }
    }

    /// What one filter field holds, per the original's switch
    /// (sub_8413fc @ 0x8413fc): most cases read a string
    /// (FilterValue::Text), the rating case compares numbers and the
    /// two flag cases ignore the pattern.
    fn filter_value(&self, f: &MusicFile) -> FilterValue {
        use Field::*;
        // fields.get() borrows; wrap into an owned Text value.
        let txt = |v: &str| FilterValue::Text(v.to_string());
        match FILTER_FIELDS[self.filter_field.min(FILTER_FIELDS.len() - 1)] {
            "File name" => FilterValue::Text(f.name.clone()),
            "Artist" => txt(f.fields.get(Artist)),
            "Album" => txt(f.fields.get(Album)),
            "Title" => txt(f.fields.get(Title)),
            "Year" => txt(f.fields.get(Year)),
            "Genre" => txt(f.fields.get(Genre)),
            "Comment" => txt(f.fields.get(Comment)),
            "Track #" => FilterValue::Text(with_total(&f.fields.get(Track), &f.fields.get(TrackTotal))),
            "Composer" => txt(f.fields.get(Composer)),
            "Orig. Artist" => txt(f.fields.get(OrigArtist)),
            // case_84167c: "VBR" goes in front of the number when the
            // VBR flag at item+0x34 is set.
            "Bitrate" => FilterValue::Text(if f.is_vbr {
                format!("VBR{}", f.bitrate_kbps)
            } else {
                f.bitrate_kbps.to_string()
            }),
            // case_8416b4: the play time through sub_640954 (h:mm:ss).
            "Time" => FilterValue::Text(play_time_hmmss(f.duration_secs)),
            // case_8416c6 (0x83d881 in the column provider): the sample
            // rate column — DSD64/DSD128/DSD256 for 2822400/5644800/
            // 11289600, otherwise IntToStr of the RAW rate.
            "Hz" => FilterValue::Text(match f.sample_rate {
                2_822_400 => "DSD64".to_string(),
                5_644_800 => "DSD128".to_string(),
                11_289_600 => "DSD256".to_string(),
                r => r.to_string(),
            }),
            // Folder rows only; files report 0.
            "Subfolders" => FilterValue::Text(f.subfolder_count.to_string()),
            "Album Artist" => txt(f.fields.get(AlbumArtist)),
            "BPM" => txt(f.fields.get(Bpm)),
            "Copyright" => txt(f.fields.get(Copyright)),
            "URL" => txt(f.fields.get(Url)),
            "Lyrics" => txt(f.fields.get(Lyrics)),
            "Encoded by" => txt(f.fields.get(EncodedBy)),
            "Mood" => txt(f.fields.get(Mood)),
            "Disc #" => FilterValue::Text(with_total(&f.fields.get(Disc), &f.fields.get(DiscTotal))),
            "Album Artist" => txt(f.fields.get(AlbumArtist)),
            "Conductor" => txt(f.fields.get(Conductor)),
            "ISRC #" => txt(f.fields.get(Isrc)),
            "Catalog #" => txt(f.fields.get(Catalog)),
            "Label" => txt(f.fields.get(Label)),
            // case_84185d: the compilation flag at item+0x89.
            "Compilation" => {
                let v = f.fields.get(Compilation);
                FilterValue::Flag(!v.trim().is_empty() && v != "0" && !v.eq_ignore_ascii_case("false"))
            }
            "Remixed by" => txt(f.fields.get(RemixedBy)),
            "Rating" => txt(f.fields.get(Rating)),
            "Lyricist" => txt(f.fields.get(Lyricist)),
            "File Ext." => FilterValue::Text(f.extension()),
            "Initial Key" => txt(f.fields.get(InitialKey)),
            "Bit Depth" => FilterValue::Text(f.bit_depth.map(|d| d.to_string()).unwrap_or_default()),
            _ => FilterValue::Text(f.tag_kind.clone()),
        }
    }

    /// Rows after view-mode and filter are applied.
    pub fn visible_rows(&self) -> Vec<usize> {
        let mut rows: Vec<usize> = (0..self.files.len())
            .filter(|i| self.view_mode.matches(&self.files[*i]))
            .filter(|i| !(self.hide_checked && self.checked[*i]))
            .collect();
        if self.filter_active {
            let needle = self.filter_text.clone();
            rows.retain(|i| {
                let f = &self.files[*i];
                match self.filter_value(f) {
                    FilterValue::Text(hay) => filter_match(&hay, &needle),
                    // case_8416e7/0x84185d: the flag fields ignore the text
                    // and keep the file only when the flag is set.
                    FilterValue::Flag(on) => on,
                }
            });
        }
        if let Some((col, asc)) = self.sort {
            let key = |f: &MusicFile| -> String {
                match col {
                    SortColumn::Name => f.name.to_lowercase(),
                    SortColumn::Title => f.fields.title.to_lowercase(),
                    SortColumn::Artist => f.fields.artist.to_lowercase(),
                    SortColumn::Album => f.fields.album.to_lowercase(),
                    SortColumn::Year => f.fields.year.clone(),
                    SortColumn::Track => format!("{:04}", f.fields.track.parse::<u32>().unwrap_or(9999)),
                    SortColumn::Genre => f.fields.genre.to_lowercase(),
                    SortColumn::Tag => f.tag_kind.clone(),
                    SortColumn::Time => format!("{:06}", f.duration_secs as u32),
                    SortColumn::Bitrate => format!("{:05}", f.bitrate_kbps),
                    SortColumn::Size => format!("{:012}", f.size_bytes),
                    SortColumn::Hz => format!("{:08}", f.sample_rate),
                    // Folder rows only; zero-padded so "most subfolders"
                    // sorts predictably in both directions.
                    SortColumn::Subfolders => format!("{:04}", f.subfolder_count),
                    SortColumn::AlbumArtist => f.fields.album_artist.to_lowercase(),
                }
            };
            if asc {
                rows.sort_by_cached_key(|a| key(&self.files[*a]));
            } else {
                rows.sort_by_cached_key(|a| std::cmp::Reverse(key(&self.files[*a])));
            }
        }
        self.hug_expanded_children(&mut rows);
        rows
    }

    /// Keeps an expanded folder's children directly beneath it in the
    /// visible order. A column sort (e.g. by subfolder count) otherwise
    /// scatters them across the list, which reads as "the folder did not
    /// expand". The sort still decides the folder order; this only pulls
    /// each expanded folder's subtree next to it.
    fn hug_expanded_children(&self, rows: &mut Vec<usize>) {
        if self.expanded_rows.is_empty() {
            return;
        }
        let position: std::collections::HashMap<&PathBuf, usize> = rows
            .iter()
            .enumerate()
            .map(|(i, &r)| (&self.files[r].path, i))
            .collect();
        let mut used = vec![false; rows.len()];
        let mut out: Vec<usize> = Vec::with_capacity(rows.len());

        // A column sort orders every row globally, so an album's tracks
        // can sort BEFORE the album row itself (file names start with
        // digits, album names with letters). Children of an expanded
        // folder that is itself in the list are therefore claimed up
        // front: however the sort orders them, they are emitted under
        // their folder, never standalone before it.
        fn claim(
            folder_idx: usize,
            rows: &[usize],
            files: &[crate::data::MusicFile],
            expanded: &HashMap<PathBuf, Vec<MusicFile>>,
            position: &std::collections::HashMap<&PathBuf, usize>,
            claimed: &mut [bool],
        ) {
            let folder = &files[rows[folder_idx]];
            if let Some(children) = expanded.get(&folder.path) {
                for c in children {
                    if let Some(&ci) = position.get(&c.path) {
                        if ci != folder_idx && !claimed[ci] {
                            claimed[ci] = true;
                            let cf = &files[rows[ci]];
                            if cf.is_dir && expanded.contains_key(&cf.path) {
                                claim(ci, rows, files, expanded, position, claimed);
                            }
                        }
                    }
                }
            }
        }
        let mut claimed = vec![false; rows.len()];
        for idx in 0..rows.len() {
            let f = &self.files[rows[idx]];
            if f.is_dir && self.expanded_rows.contains_key(&f.path) {
                claim(idx, rows, &self.files, &self.expanded_rows, &position, &mut claimed);
            }
        }

        // Depth-first walk over the unclaimed rows, emitting an expanded
        // folder's children (in the current sort's order) right after it.
        fn emit(
            rows: &[usize],
            files: &[crate::data::MusicFile],
            expanded: &HashMap<PathBuf, Vec<MusicFile>>,
            position: &std::collections::HashMap<&PathBuf, usize>,
            used: &mut [bool],
            out: &mut Vec<usize>,
            start: usize,
        ) {
            let mut stack = vec![start];
            while let Some(idx) = stack.pop() {
                if used[idx] {
                    continue;
                }
                used[idx] = true;
                out.push(rows[idx]);
                let f = &files[rows[idx]];
                if f.is_dir {
                    if let Some(children) = expanded.get(&f.path) {
                        let mut child_rows: Vec<usize> = children
                            .iter()
                            .filter_map(|c| position.get(&c.path).copied())
                            .filter(|&p| p != idx && !used[p])
                            .collect();
                        // The children follow the active sort's order.
                        child_rows.sort_unstable();
                        child_rows.reverse(); // stack pops in stored order
                        for cr in child_rows {
                            stack.push(cr);
                        }
                    }
                }
            }
        }
        for start in 0..rows.len() {
            if used[start] || claimed[start] {
                continue;
            }
            emit(rows, &self.files, &self.expanded_rows, &position, &mut used, &mut out, start);
        }
        // Safety net: a claimed row whose folder never appeared still
        // shows, in the sort's order.
        for idx in 0..rows.len() {
            if !used[idx] {
                used[idx] = true;
                out.push(rows[idx]);
            }
        }
        *rows = out;
    }

    pub fn total_time(&self, only_checked: bool) -> String {
        let secs: f64 = self
            .files
            .iter()
            .enumerate()
            .filter(|(i, _)| !only_checked || self.checked[*i])
            .map(|(_, f)| f.duration_secs)
            .sum();
        let s = secs.round() as u64;
        format!("{}:{:02}:{:02}", s / 3600, (s % 3600) / 60, s % 60)
    }

    /// Load a row's embedded cover if it is not held in memory (bulk
    /// scans leave the bytes out; `has_cover` says whether to expect one).
    /// Returns the cover after the call.
    pub fn ensure_cover(&mut self, i: usize) {
        if i < self.files.len()
            && self.files[i].cover.is_none()
            && self.files[i].has_cover
            && !self.files[i].is_dir
        {
            self.files[i].cover = data::read_cover(&self.files[i].path);
        }
    }

    /// The number of cover textures kept before least-recently-used
    /// entries are dropped. Covers are re-decoded from disk on demand,
    /// so eviction is cheap; unbounded growth was OOM-killing the app
    /// after long browsing sessions.
    const TEXTURE_CACHE_MAX: usize = 24;
    const TEXTURE_CACHE_TTL: std::time::Duration = std::time::Duration::from_secs(120);

    pub fn cover_texture(&mut self, ctx: &Context, key: &str, bytes: &[u8]) -> Option<&egui::TextureHandle> {
        let now = std::time::Instant::now();
        if !self.textures.contains_key(key) {
            if let Ok(img) = image::load_from_memory(bytes) {
                let rgba = img.to_rgba8();
                let size = [rgba.width() as usize, rgba.height() as usize];
                let color = egui::ColorImage::from_rgba_unmultiplied(size, rgba.as_raw());
                let tex = ctx.load_texture(key, color, egui::TextureOptions::default());
                self.textures.insert(key.to_string(), (tex, now));
            } else {
                return None;
            }
        }
        if let Some(entry) = self.textures.get_mut(key) {
            entry.1 = now;
        }
        // Evict least-recently-used covers once the cache outgrows its cap
        // (or entries have clearly expired).
        if self.textures.len() > Self::TEXTURE_CACHE_MAX {
            let expired: Vec<String> = self
                .textures
                .iter()
                .filter(|(_, (_, stamp))| now.duration_since(*stamp) > Self::TEXTURE_CACHE_TTL)
                .map(|(k, _)| k.clone())
                .collect();
            for k in expired {
                self.textures.remove(&k);
            }
            while self.textures.len() > Self::TEXTURE_CACHE_MAX {
                let oldest = self
                    .textures
                    .iter()
                    .min_by_key(|(_, (_, stamp))| *stamp)
                    .map(|(k, _)| k.clone());
                match oldest {
                    Some(k) => {
                        self.textures.remove(&k);
                    }
                    None => break,
                }
            }
        }
        self.textures.get(key).map(|(tex, _)| tex)
    }

    /// The Rename Files action (actMainFunctions_Rename).
    pub fn do_rename(&mut self, preview: bool) {
        if !mask::mask_has_variables(&self.rename_mask) {
            self.warn("First fill in the \"File name mask\"!");
            return;
        }
        let indices = self.checked_indices();
        if indices.is_empty() {
            self.warn("Nothing to do!\nSelect (check) the files first.");
            return;
        }
        let opts = mask::RenameOptions {
            case: mask::Case::from_index(self.rename_case),
            case_enabled: self.rename_case_enabled,
            replace_spaces_with_underscores: self.replace_spaces,
            remove_leading_zero_in_disc: self.remove_leading_zero_disc,
        };
        let total = indices.len() as u32;
        let mut batch = UndoBatch { pairs: Vec::new() };
        let mut errors: Vec<String> = Vec::new();
        let mut done = 0usize;

        // Numbered 1..N in list order: sub_cae988 walks the tree with
        // GetFirst/GetNext (0x83ac9c / 0x83aca4) and counts checked nodes.
        for (n, i) in indices.iter().enumerate() {
            let f = &self.files[*i];
            let Some(stem) = mask::build_new_name(f, &self.rename_mask, n as u32 + 1, total, &opts)
            else {
                errors.push(format!("Error in file or file does not contain tag:\r\n{}", f.name));
                continue;
            };
            if stem.trim().is_empty() {
                continue;
            }
            if preview {
                continue;
            }
            // sub_ca0821's final block (0xca0e00-0xca0e21): after the whole
            // name is built and cased, the extension is re-cased on its own —
            // CharLowerBuff (lower) for the checkbox OFF and every radio
            // except "UPPER" (index 1), CharUpperBuff only when the Case
            // checkbox is on AND the UPPER radio is selected.
            let case_ext = |e: &str| {
                if opts.case_enabled && opts.case == mask::Case::Upper {
                    e.to_uppercase()
                } else {
                    e.to_lowercase()
                }
            };
            // Real file: mask may contain '\' to create folder structure.
            let rel = stem.replace('/', "\\");
            let old_path = f.path.clone();
            let ext = case_ext(&f.extension());
            let parent = old_path.parent().unwrap_or(Path::new(".")).to_path_buf();
            let mut new_path = parent.join(format!("{rel}.{ext}"));
            if let Some(dir) = new_path.parent() {
                let _ = std::fs::create_dir_all(dir);
            }
            if new_path.exists() && new_path != old_path {
                // The original's default (option "Don't rename file if file
                // with this name already exists" off): make "name (1).ext",
                // "name (2).ext" ... via sub_c924a8 with the format string
                // " (%d)" at 0xc9260c, counting from 1.
                let mut n = 1u32;
                while new_path.exists() {
                    new_path = parent.join(format!("{rel} ({n}).{ext}"));
                    n += 1;
                }
            }
            // sub_6d6d8c at 0x6d6d8c (Deep pass 11, built-in lifter): GetFileAttributesW,
            // and when the read-only bit (1) is set it is cleared (SetFileAttributesW with
            // attr ^ 1) before the file is moved.
            if let Ok(meta) = std::fs::metadata(&old_path) {
                let mut perms = meta.permissions();
                if perms.readonly() {
                    perms.set_readonly(false);
                    let _ = std::fs::set_permissions(&old_path, perms);
                }
            }
            match std::fs::rename(&old_path, &new_path) {
                Ok(()) => {
                    batch.pairs.push((new_path.clone(), old_path.clone()));
                    // sub_cae988 after the move (0xcaef9f+): when a sibling
                    // "<stem>.cdg" file exists (literal ".cdg" at 0xcaf364),
                    // it is renamed to follow the music file.
                    if let (Some(old_stem), Some(new_stem)) =
                        (old_path.file_stem(), new_path.file_stem())
                    {
                        let old_cdg = old_path.with_file_name(format!("{}.cdg", old_stem.to_string_lossy()));
                        if old_cdg.exists() {
                            let new_cdg = new_path.with_file_name(format!("{}.cdg", new_stem.to_string_lossy()));
                            if new_cdg != old_cdg {
                                let _ = std::fs::rename(&old_cdg, &new_cdg);
                            }
                        }
                    }
                    self.files[*i].path = new_path.clone();
                    self.files[*i].name = new_path
                        .file_name()
                        .map(|n| n.to_string_lossy().into_owned())
                        .unwrap_or_default();
                    // The scan's caches keep rows by path too: without
                    // the remap, a later re-aggregation would resurrect
                    // the old name (and miss the new row entirely).
                    self.remap_renamed(&old_path, &new_path);
                    done += 1;
                }
                Err(e) => errors.push(format!(
                    "Can't rename file or folder {}.\r\nError message: {}",
                    f.name, e
                )),
            }
        }

        if preview {
            self.dlg.show_rename_preview = true;
            return;
        }
        if done > 0 {
            self.undo_stack.push(batch);
            self.say(format!("Renamed {done} file(s)."));
        } else if errors.is_empty() {
            self.warn("Nothing to do!");
        }
        if !errors.is_empty() {
            let shown: Vec<String> = errors.iter().take(3).cloned().collect();
            let more = errors.len() - shown.len();
            let mut msg = shown.join("\n");
            if more > 0 {
                msg.push_str(&format!("\n...and {more} more"));
            }
            self.warn(msg);
        }
    }

    /// Remaps a renamed file or folder through every path-keyed cache:
    /// the scan's per-folder children (rows and keys), the expansion
    /// rows, and the left tree's memo, so nothing under the old path
    /// lingers and later re-aggregations find the new path.
    fn remap_renamed(&mut self, old: &Path, new: &Path) {
        let fix_row = |row: &mut MusicFile| {
            if row.path == *old {
                row.path = new.to_path_buf();
                row.name = new
                    .file_name()
                    .map(|n| n.to_string_lossy().into_owned())
                    .unwrap_or_default();
            }
        };
        for (_, children) in self.children_cache.iter_mut() {
            for row in children.iter_mut() {
                fix_row(row);
            }
        }
        for (_, children) in self.expanded_rows.iter_mut() {
            for row in children.iter_mut() {
                fix_row(row);
            }
        }
        let rekey = |map: &mut HashMap<PathBuf, Vec<MusicFile>>| {
            let moved: Vec<(PathBuf, Vec<MusicFile>)> = map
                .iter()
                .filter(|(k, _)| k.starts_with(old) && k.as_path() != old)
                .map(|(k, v)| (new.join(k.strip_prefix(old).unwrap_or(k)), v.clone()))
                .collect();
            for (k, v) in moved {
                let old_key = old.join(k.strip_prefix(new).unwrap_or(&k));
                map.remove(&old_key);
                map.insert(k, v);
            }
            if let Some(children) = map.remove(old) {
                map.insert(new.to_path_buf(), children);
            }
        };
        rekey(&mut self.children_cache);
        rekey(&mut self.expanded_rows);
        // The left tree's memo is path-keyed plain paths.
        let moved: Vec<(PathBuf, Vec<PathBuf>)> = self
            .folder_children
            .iter()
            .filter(|(k, _)| k.starts_with(old))
            .map(|(k, v)| (new.join(k.strip_prefix(old).unwrap_or(k)), v.clone()))
            .collect();
        for (k, v) in moved {
            let old_key = old.join(k.strip_prefix(new).unwrap_or(&k));
            self.folder_children.remove(&old_key);
            self.folder_children.insert(k, v);
        }
        if let Some(children) = self.folder_children.remove(old) {
            let kids = children
                .into_iter()
                .map(|k| if k == *old { new.to_path_buf() } else if k.starts_with(old) { new.join(k.strip_prefix(old).unwrap_or(&k)) } else { k })
                .collect();
            self.folder_children.insert(new.to_path_buf(), kids);
        }
    }

    pub fn undo_rename(&mut self) {        match self.undo_stack.pop() {
            Some(mut b) => {
                let mut undone = 0;
                while let Some((new, old)) = b.pairs.pop() {
                    if std::fs::rename(&new, &old).is_ok() {
                        for f in &mut self.files {
                            if f.path == new {
                                f.path = old.clone();
                                f.name = old
                                    .file_name()
                                    .map(|n| n.to_string_lossy().into_owned())
                                    .unwrap_or_default();
                            }
                        }
                        undone += 1;
                    }
                }
                self.say(format!("Undone {undone} rename(s)."));
            }
            None => self.warn("Nothing to undo."),
        }
    }

    /// Save Tags from the Multi File Tag Editor to all checked files.
    pub fn save_multi_tags(&mut self) {
        let indices = self.selected_file_indices();
        if indices.is_empty() {
            self.warn("Before using \"Save tags\" you need to select (check) the files.");
            return;
        }
        let fields_to_write: Vec<Field> = self
            .multi_checked
            .iter()
            .filter(|(_, c)| *c)
            .map(|(f, _)| *f)
            .collect();
        if fields_to_write.is_empty() {
            self.warn("Nothing to do!\nCheck the fields to save first.");
            return;
        }
        let mut values = self.multi_values.clone();
        if self.multi_case_enabled {
            let case = mask::Case::from_index(self.multi_case);
            for f in &fields_to_write {
                let v = case.apply(values.get(*f));
                values.set(*f, &v);
            }
        }
        let jobs: Vec<SaveJob> = indices
            .iter()
            .map(|&i| SaveJob {
                index: i,
                path: self.files[i].path.clone(),
                keep_cover: self.files[i].cover.is_some(),
                ops: vec![FileWrite::SaveFields {
                    fields: values.clone(),
                    checked: fields_to_write.clone(),
                }],
            })
            .collect();
        self.start_save(
            format!("Saving tags to {} file(s)...", jobs.len()),
            jobs,
            |done| format!("Saved tags to {done} file(s)."),
        );
    }

    /// Remove Tags from every checked file.
    pub fn remove_tags_selected(&mut self) {
        let indices = self.selected_file_indices();
        if indices.is_empty() {
            self.warn("Before using \"Remove tags\" you need to select (check) the files.");
            return;
        }
        self.dlg.confirm_remove = Some(indices);
    }

    /// Copy tag from the focused file.
    pub fn copy_tag(&mut self) {
        if let Some(i) = self.focused {
            self.clip_tag = Some(self.files[i].fields.clone());
            self.say("Tag copied. Use Paste Tag to write it into other files.");
        }
    }

    /// Paste the clipboard tag into the given rows.
    pub fn paste_tag(&mut self, indices: &[usize]) {
        let Some(tag) = self.clip_tag.clone() else {
            self.warn("Nothing to paste!");
            return;
        };
        let jobs: Vec<SaveJob> = indices
            .iter()
            .map(|&i| SaveJob {
                index: i,
                path: self.files[i].path.clone(),
                keep_cover: self.files[i].cover.is_some(),
                ops: vec![FileWrite::SaveFields {
                    fields: tag.clone(),
                    checked: ALL_FIELDS.to_vec(),
                }],
            })
            .collect();
        self.start_save(
            format!("Pasting tag into {} file(s)...", jobs.len()),
            jobs,
            |done| format!("Paste Tag to {done} File(s) done."),
        );
    }

    /// Copy from Focused File into the multi-file editor.
    pub fn copy_from_focused(&mut self) {
        if let Some(i) = self.focused {
            self.multi_values = self.files[i].fields.clone();
            self.say("Copied the focused file's fields into the editor.");
        }
    }

    /// Get Tags from File Name -> Write Tags.
    pub fn file_to_tag(&mut self, preview: bool) {
        if !mask::mask_has_variables(&self.f2t_mask) {
            self.warn("First fill in the \"File name mask\"!");
            return;
        }
        let indices = self.checked_indices();
        if indices.is_empty() {
            self.warn("Nothing to do!\nSelect (check) the files first.");
            return;
        }
        let opts = mask::ParseOptions {
            case: mask::Case::from_index(self.f2t_case),
            case_enabled: self.f2t_case_enabled,
            replace_underscores_with_spaces: self.replace_underscores,
        };
        let mut errors = Vec::new();
        let mut done = 0;
        for i in &indices {
            let f = &self.files[*i];
            match mask::parse_file_name(&f.file_stem(), &self.f2t_mask, &opts) {
                Ok(pairs) => {
                    if preview {
                        continue;
                    }
                    let mut new_fields = f.fields.clone();
                    let mut any = false;
                    for (field, value) in &pairs {
                        new_fields.set(*field, value);
                        any = true;
                    }
                    if !any {
                        continue;
                    }
                    let checked: Vec<Field> = pairs.iter().map(|(fl, _)| *fl).collect();
                    match data::save_fields(&f.path, &new_fields, &checked) {
                        Ok(()) => {
                            if let Some(reloaded) = data::read_file(&f.path) {
                                self.files[*i] = reloaded;
                            }
                            done += 1;
                        }
                        Err(e) => errors.push(e),
                    }
                }
                Err(e) => errors.push(format!("{}\r\nFile name: {}", e, f.name)),
            }
        }
        if preview {
            self.dlg.show_f2t_preview = true;
            return;
        }
        if done > 0 {
            self.say(format!("Written tags to {done} file(s)."));
        } else if errors.is_empty() {
            self.warn("Nothing to do!");
        }
        if !errors.is_empty() {
            self.warn(errors.join("\n"));
        }
    }

    /// Apply a track # formatting to every checked file.
    pub fn format_track(&mut self, fmt: TrackFormat) {
        let indices = self.checked_indices();
        if indices.is_empty() {
            self.warn("Nothing to do!\nSelect (check) the files first.");
            return;
        }
        let count = indices.len() as u32;
        let mut done = 0;
        let mut errors = Vec::new();
        for i in &indices {
            let f = &self.files[*i];
            let (track, total) = fmt.apply(&f.fields.track, &f.fields.track_total, count);
            // The original saves a file only when the processed value
            // differs from the original (sub_ca9120 compares the result
            // with the saved raw string at the end of each step). Compare
            // the displayed "01/14" pair, not just the two halves: a
            // reader splits that into track "01" and total "14", so
            // comparing only the halves makes "01/14" -> "01" look like
            // a no-op and skips the file.
            if with_total(&track, &total)
                == with_total(&f.fields.track, &f.fields.track_total)
            {
                continue;
            }
            let mut new_fields = f.fields.clone();
            new_fields.track = track;
            new_fields.track_total = total;
            let checked = vec![Field::Track, Field::TrackTotal];
            match data::save_fields(&f.path, &new_fields, &checked) {
                Ok(()) => {
                    if let Some(reloaded) = data::read_file(&f.path) {
                        self.files[*i] = reloaded;
                    }
                    done += 1;
                }
                Err(e) => errors.push(e),
            }
        }
        if done > 0 {
            self.say(format!("{}: applied to {done} file(s).", fmt.label()));
        }
        if !errors.is_empty() {
            self.warn(errors.join("\n"));
        }
    }

    /// Auto Fill Track # (and Episode # in the original; we fill track).
    pub fn auto_fill(&mut self, opts: tools::AutoFill) {
        let indices = self.checked_indices();
        if indices.is_empty() {
            self.warn("Auto fill track # for all selected files?\nSelect (check) the files first.");
            return;
        }
        let selected_count = indices.len() as u32;
        let mut done = 0;
        let mut errors = Vec::new();
        // The original's zero width uses the number of CHECKED files in the
        // file's folder (sub_caa614 at 0xcaa614 and sub_caa6a8 at 0xcaa6a8,
        // called from the Yes handler at 0xcab300; both count items whose
        // check flag is set). The dialog captures
        // `start - 1` (caa73c line 281) and the handler increments it before
        // each file (cab300 line 31); when sub_722504 reports the scope
        // ended the counter is zeroed, so later folders restart at 1.
        // The original also filters the count by a visibility test chosen by
        // form+0x8d8 (check state when set; see MECHANICS.md, pass 8). In
        // checkbox mode that test is the check state, so this count matches.
        let mut counter = opts.start.saturating_sub(1);
        let mut last_folder: Option<PathBuf> = None;
        let mut first_file = true;
        for &i in &indices {
            let folder = self.files[i].path.parent().map(Path::to_path_buf);
            if !first_file && folder != last_folder {
                counter = 0;
            }
            first_file = false;
            last_folder = folder.clone();
            counter = counter.saturating_add(1);
            let scope_count = match &folder {
                Some(folder) => indices
                    .iter()
                    .filter(|&&j| self.files[j].path.parent() == Some(folder.as_path()))
                    .count() as u32,
                None => 0,
            };
            let f = &self.files[i];
            let (track, total) =
                tools::auto_fill_track(counter, scope_count, selected_count, &opts);
            let mut new_fields = f.fields.clone();
            new_fields.track = track;
            if opts.use_total {
                new_fields.track_total = total;
            }
            let checked = if opts.use_total {
                vec![Field::Track, Field::TrackTotal]
            } else {
                vec![Field::Track]
            };
            match data::save_fields(&f.path, &new_fields, &checked) {
                Ok(()) => {
                    if let Some(reloaded) = data::read_file(&f.path) {
                        self.files[i] = reloaded;
                    }
                    done += 1;
                }
                Err(e) => errors.push(e),
            }
        }
        if done > 0 {
            self.say(format!("Auto filled track # in {done} file(s)."));
        }
        if !errors.is_empty() {
            self.warn(errors.join("\n"));
        }
    }

    /// Swap two fields in every checked file.
    pub fn swap_selected(&mut self, a: Field, b: Field) {
        if a == b {
            self.warn("Cannot swap tag field with it destination!");
            return;
        }
        let indices = self.checked_indices();
        if indices.is_empty() {
            self.warn("Cannot swap tag field with it destination!\nSelect (check) the files first.");
            return;
        }
        let mut done = 0;
        let mut errors = Vec::new();
        for i in &indices {
            let f = &self.files[*i];
            let mut new_fields = f.fields.clone();
            tools::swap_fields(&mut new_fields, a, b);
            let checked = vec![a, b];
            match data::save_fields(&f.path, &new_fields, &checked) {
                Ok(()) => {
                    if let Some(reloaded) = data::read_file(&f.path) {
                        self.files[*i] = reloaded;
                    }
                    done += 1;
                }
                Err(e) => errors.push(e),
            }
        }
        if done > 0 {
            self.say(format!("Swapped {} <-> {} in {done} file(s).", a.label(), b.label()));
        }
        if !errors.is_empty() {
            self.warn(errors.join("\n"));
        }
    }

    /// Copy Text from One Tag Field to Another, for every checked file.
    pub fn copy_field_selected(&mut self, from: Field, to: Field) {
        if from == to {
            self.warn("Cannot copy tag field to this destination!");
            return;
        }
        let indices = self.checked_indices();
        if indices.is_empty() {
            self.warn("Cannot copy tag field to this destination!\nSelect (check) the files first.");
            return;
        }
        let mut done = 0;
        let mut errors = Vec::new();
        for i in &indices {
            let f = &self.files[*i];
            let mut new_fields = f.fields.clone();
            tools::copy_field(&mut new_fields, from, to);
            let checked = vec![to];
            match data::save_fields(&f.path, &new_fields, &checked) {
                Ok(()) => {
                    if let Some(reloaded) = data::read_file(&f.path) {
                        self.files[*i] = reloaded;
                    }
                    done += 1;
                }
                Err(e) => errors.push(e),
            }
        }
        if done > 0 {
            self.say(format!(
                "Copied {} to {} in {done} file(s).",
                from.label(),
                to.label()
            ));
        }
        if !errors.is_empty() {
            self.warn(errors.join("\n"));
        }
    }

    /// An Artist Field Tool applied to every checked file.
    pub fn artist_tool(&mut self, tool: ArtistTool) {
        let indices = self.checked_indices();
        if indices.is_empty() {
            self.warn("Nothing to do!\nSelect (check) the files first.");
            return;
        }
        let mut done = 0;
        let mut errors = Vec::new();
        for i in &indices {
            let f = &self.files[*i];
            let new_artist = tool.apply(&f.fields.artist);
            if new_artist == f.fields.artist {
                continue;
            }
            let mut new_fields = f.fields.clone();
            new_fields.artist = new_artist;
            match data::save_fields(&f.path, &new_fields, &[Field::Artist]) {
                Ok(()) => {
                    if let Some(reloaded) = data::read_file(&f.path) {
                        self.files[*i] = reloaded;
                    }
                    done += 1;
                }
                Err(e) => errors.push(e),
            }
        }
        if done > 0 {
            self.say(format!("{}: applied to {done} file(s).", tool.label()));
        } else {
            self.say("Nothing to do!");
        }
        if !errors.is_empty() {
            self.warn(errors.join("\n"));
        }
    }

    /// Remove trailing (or all) spaces in every checked file's fields.
    pub fn remove_spaces(&mut self, all: bool) {
        let indices = self.checked_indices();
        if indices.is_empty() {
            self.warn("Nothing to do!\nSelect (check) the files first.");
            return;
        }
        let mut done = 0;
        let mut errors = Vec::new();
        for i in &indices {
            let f = &self.files[*i];
            let mut new_fields = f.fields.clone();
            if all {
                tools::remove_all_spaces(&mut new_fields);
            } else {
                tools::remove_trailing_spaces(&mut new_fields);
            }
            let checked: Vec<Field> = ALL_FIELDS.to_vec();
            match data::save_fields(&f.path, &new_fields, &checked) {
                Ok(()) => {
                    if let Some(reloaded) = data::read_file(&f.path) {
                        self.files[*i] = reloaded;
                    }
                    done += 1;
                }
                Err(e) => errors.push(e),
            }
        }
        if done > 0 {
            self.say(format!("Removed spaces in {done} file(s)."));
        }
        if !errors.is_empty() {
            self.warn(errors.join("\n"));
        }
    }

    /// Save an .m3u playlist of the given rows.
    pub fn save_playlist(&mut self, indices: &[usize], path: &Path) {
        let mut out = String::from("#EXTM3U\n");
        for i in indices {
            let f = &self.files[*i];
            let secs = f.duration_secs.round() as i64;
            let artist_title = if f.fields.artist.is_empty() {
                f.fields.title.clone()
            } else if f.fields.title.is_empty() {
                f.fields.artist.clone()
            } else {
                format!("{} - {}", f.fields.artist, f.fields.title)
            };
            out.push_str(&format!("#EXTINF:{secs},{artist_title}\n{}\n", f.path.display()));
        }
        match std::fs::write(path, out) {
            Ok(()) => self.say(format!("Playlist \"{}\" successfully saved!", path.display())),
            Err(e) => self.warn(format!("Can't save playlist: {e}")),
        }
    }

    /// Export tags (CSV / TXT / HTML / XML).
    pub fn export(&mut self, indices: &[usize], fields: &[Field], path: &Path, fmt: ui_dialogs::ExportFormat) {
        let esc = |s: &str| -> String {
            match fmt {
                ui_dialogs::ExportFormat::Csv => s.replace('"', "\"\""),
                ui_dialogs::ExportFormat::Html => s
                    .replace('&', "&amp;")
                    .replace('<', "&lt;")
                    .replace('>', "&gt;"),
                ui_dialogs::ExportFormat::Xml => s
                    .replace('&', "&amp;")
                    .replace('<', "&lt;")
                    .replace('>', "&gt;"),
                _ => s.to_string(),
            }
        };
        let body = match fmt {
            ui_dialogs::ExportFormat::Csv => {
                let mut s = fields.iter().map(|f| f.label()).collect::<Vec<_>>().join(",") + "\n";
                for i in indices {
                    let f = &self.files[*i];
                    let row: Vec<String> = fields
                        .iter()
                        .map(|fl| format!("\"{}\"", esc(f.fields.get(*fl))))
                        .collect();
                    s.push_str(&row.join(","));
                    s.push('\n');
                }
                s
            }
            ui_dialogs::ExportFormat::Txt => {
                let mut s = String::new();
                for i in indices {
                    let f = &self.files[*i];
                    s.push_str(&f.name);
                    s.push('\n');
                    for fl in fields {
                        s.push_str(&format!("  {}: {}\n", fl.label(), f.fields.get(*fl)));
                    }
                    s.push('\n');
                }
                s
            }
            ui_dialogs::ExportFormat::Html => {
                let mut s = String::from("<!DOCTYPE html>\n<html>\n<head><meta charset=\"utf-8\"><title>Tag export</title></head>\n<body>\n<table border=\"1\">\n<tr>");
                for fl in fields {
                    s.push_str(&format!("<th>{}</th>", esc(fl.label())));
                }
                s.push_str("</tr>\n");
                for i in indices {
                    let f = &self.files[*i];
                    s.push_str("<tr>");
                    for fl in fields {
                        s.push_str(&format!("<td>{}</td>", esc(f.fields.get(*fl))));
                    }
                    s.push_str("</tr>\n");
                }
                s.push_str("</table>\n</body>\n</html>\n");
                s
            }
            ui_dialogs::ExportFormat::Xml => {
                let mut s = String::from("<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<tracks>\n");
                for i in indices {
                    let f = &self.files[*i];
                    s.push_str("  <track>\n");
                    for fl in fields {
                        s.push_str(&format!(
                            "    <{tag}>{value}</{tag}>\n",
                            tag = format!("{:?}", fl).to_lowercase(),
                            value = esc(f.fields.get(*fl))
                        ));
                    }
                    s.push_str("  </track>\n");
                }
                s.push_str("</tracks>\n");
                s
            }
        };
        match std::fs::write(path, body) {
            Ok(()) => self.say(format!(
                "Tags information from {} files successfully exported!",
                indices.len()
            )),
            Err(e) => self.warn(format!("Can't save export file: {e}")),
        }
    }

    /// Open the focused file with the system default music player.
    pub fn play_file(&mut self, i: usize) {
        let f = &self.files[i];
        #[cfg(unix)]
        let opened = std::process::Command::new("xdg-open")
            .arg(&f.path)
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .spawn()
            .map(|_| ());
        #[cfg(windows)]
        let opened = crate::windows_open::open_default(&f.path);
        #[cfg(not(any(unix, windows)))]
        let opened: Result<(), String> = Err("unsupported platform".into());
        match opened {
            Ok(_) => self.say(format!("Play file: {}", f.name)),
            Err(e) => self.warn(format!(
                "Music player not found ({e}).\nPlease select a music player, or open the file yourself:\n{}",
                f.path.display()
            )),
        }
    }

    /// Ask before deleting the checked files. Both the File menu and the
    /// Delete key come through here so they behave identically.
    pub fn ask_delete_selected(&mut self) {
        let indices = self.checked_indices();
        if indices.is_empty() {
            self.warn("Nothing to delete — check files first.");
        } else {
            self.dlg.confirm_delete = Some(indices);
        }
    }

    /// The folder F6/F7 acts on: a selected/focused folder row wins, then
    /// the folder currently open in the file list.
    pub fn folder_rename_target(&self) -> Option<PathBuf> {
        let from_checked = self.checked_indices().into_iter().find_map(|i| {
            let f = self.files.get(i)?;
            f.is_dir.then(|| f.path.clone())
        });
        from_checked.or_else(|| {
            self.focused.and_then(|i| {
                let f = self.files.get(i)?;
                f.is_dir.then(|| f.path.clone())
            })
        }).or_else(|| self.folder.clone())
    }

    /// Open the Mask Editor for folder renaming. The chosen mask is kept
    /// across restarts and applied to the folder when the editor is accepted.
    pub fn open_folder_mask_editor(&mut self) {
        let Some(target) = self.folder_rename_target() else {
            self.warn("There is no folder to rename. Open a folder or select a folder row first.");
            return;
        };
        let current = self.folder_mask.clone();
        self.dlg.open_folder_mask_editor(&current, target);
    }

    /// Open the Mask Editor for renaming selected track(s). The chosen mask
    /// is kept across restarts and applied to the selected file(s) on OK.
    pub fn open_file_name_mask_editor(&mut self) {
        let mut targets = self.selected_file_indices();
        if targets.is_empty() {
            if let Some(i) = self.focused {
                if self.files.get(i).is_some_and(|f| !f.is_dir) {
                    targets.push(i);
                }
            }
        }
        if targets.is_empty() {
            self.warn("There is no file selected. Select one or more tracks first.");
            return;
        }
        let current = self.rename_mask.clone();
        self.dlg.open_file_name_mask_editor(&current, targets);
    }

    /// Delete the checked files after confirmation.
    pub fn delete_files(&mut self, indices: &[usize]) {
        let mut done = 0;
        let mut skipped: Vec<String> = Vec::new();
        let mut keep = Vec::new();
        let mut keep_checked = Vec::new();
        let mut deleted_paths = Vec::new();
        for (i, f) in self.files.iter().enumerate() {
            if indices.contains(&i) {
                // Folders delete only when they are empty (the original's
                // behaviour); files delete outright. Anything that cannot
                // be deleted stays in the list and is reported.
                let removed = if f.is_dir {
                    // Like a file manager: a folder row is deleted with
                    // everything inside it (music files, artwork, .nfo
                    // leftovers). The confirmation dialog is the guard.
                    std::fs::remove_dir_all(&f.path).is_ok()
                } else {
                    std::fs::remove_file(&f.path).is_ok()
                };
                if removed {
                    done += 1;
                    deleted_paths.push(f.path.clone());
                } else {
                    skipped.push(f.name.clone());
                    keep.push(f.clone());
                    keep_checked.push(self.checked[i]);
                }
            } else {
                keep.push(f.clone());
                keep_checked.push(self.checked[i]);
            }
        }
        // Drop the deleted rows from the scan's caches so a rebuild or
        // re-aggregation does not resurrect them, including everything
        // beneath a deleted folder.
        let mut affected_parents: Vec<PathBuf> = Vec::new();
        for p in &deleted_paths {
            self.children_cache.remove(p);
            self.expanded_rows.remove(p);
            self.children_cache.retain(|k, _| !k.starts_with(p));
            self.expanded_rows.retain(|k, _| !k.starts_with(p));
            if let Some(parent) = p.parent().map(|p| p.to_path_buf()) {
                if let Some(children) = self.children_cache.get_mut(&parent) {
                    children.retain(|c| c.path != *p);
                }
                if let Some(children) = self.expanded_rows.get_mut(&parent) {
                    children.retain(|c| c.path != *p);
                }
                if self.children_cache.contains_key(&parent)
                    && !affected_parents.contains(&parent)
                {
                    affected_parents.push(parent);
                }
            }
        }
        // The folders above the deletion re-aggregate (track counts,
        // subfolder counts, common values), up to the loaded folder.
        for parent in affected_parents {
            self.recompute_folder_row(&parent);
        }
        self.files = keep;
        self.checked = keep_checked;
        self.focused = if self.files.is_empty() { None } else { Some(0) };
        self.selection_anchor = self.focused;
        if skipped.is_empty() {
            self.say(format!("Deleted {done} file(s)."));
        } else {
            let first = skipped.iter().take(3).cloned().collect::<Vec<_>>().join(", ");
            self.say(format!(
                "Deleted {done} file(s); could not delete {} more (no permission or file in use): {first}",
                skipped.len()
            ));
        }
    }

    /// Rename selected files using the rename mask. This is the F6 "Edit
    /// File Name" action: the Mask Editor picks the mask, then OK applies it.
    pub fn apply_file_name_mask(&mut self, indices: &[usize], mask_text: &str) {
        if !mask::mask_has_variables(mask_text) {
            self.warn("First fill in the \"File name mask\"!");
            return;
        }
        let mut targets: Vec<usize> = indices
            .iter()
            .copied()
            .filter(|i| self.files.get(*i).is_some_and(|f| !f.is_dir))
            .collect();
        targets.sort_unstable();
        targets.dedup();
        if targets.is_empty() {
            self.warn("Nothing to do!\nSelect (check) the files first.");
            return;
        }

        let opts = mask::RenameOptions {
            case: mask::Case::from_index(self.rename_case),
            case_enabled: self.rename_case_enabled,
            replace_spaces_with_underscores: self.replace_spaces,
            remove_leading_zero_in_disc: self.remove_leading_zero_disc,
        };
        let total = targets.len() as u32;
        let mut batch = UndoBatch { pairs: Vec::new() };
        let mut errors: Vec<String> = Vec::new();
        let mut done = 0usize;

        for (n, i) in targets.iter().enumerate() {
            let f = &self.files[*i];
            let Some(stem) = mask::build_new_name(f, mask_text, n as u32 + 1, total, &opts) else {
                errors.push(format!("Error in file or file does not contain tag:\r\n{}", f.name));
                continue;
            };
            if stem.trim().is_empty() {
                continue;
            }
            let case_ext = |e: &str| {
                if opts.case_enabled && opts.case == mask::Case::Upper {
                    e.to_uppercase()
                } else {
                    e.to_lowercase()
                }
            };
            let rel = stem.replace('/', "\\");
            let old_path = f.path.clone();
            let ext = case_ext(&f.extension());
            let parent = old_path.parent().unwrap_or(Path::new(".")).to_path_buf();
            let mut new_path = if ext.is_empty() {
                parent.join(&rel)
            } else {
                parent.join(format!("{rel}.{ext}"))
            };
            if let Some(dir) = new_path.parent() {
                let _ = std::fs::create_dir_all(dir);
            }
            if new_path.exists() && new_path != old_path {
                let mut n = 1u32;
                loop {
                    let candidate = if ext.is_empty() {
                        parent.join(format!("{rel} ({n})"))
                    } else {
                        parent.join(format!("{rel} ({n}).{ext}"))
                    };
                    if !candidate.exists() || candidate == old_path {
                        new_path = candidate;
                        break;
                    }
                    n += 1;
                }
            }
            if let Ok(meta) = std::fs::metadata(&old_path) {
                let mut perms = meta.permissions();
                if perms.readonly() {
                    #[allow(clippy::permissions_set_readonly_false)]
                    {
                        perms.set_readonly(false);
                        let _ = std::fs::set_permissions(&old_path, perms);
                    }
                }
            }
            match std::fs::rename(&old_path, &new_path) {
                Ok(()) => {
                    batch.pairs.push((new_path.clone(), old_path.clone()));
                    if let (Some(old_stem), Some(new_stem)) =
                        (old_path.file_stem(), new_path.file_stem())
                    {
                        let old_cdg = old_path.with_file_name(format!("{}.cdg", old_stem.to_string_lossy()));
                        if old_cdg.exists() {
                            let new_cdg = new_path.with_file_name(format!("{}.cdg", new_stem.to_string_lossy()));
                            if new_cdg != old_cdg {
                                let _ = std::fs::rename(&old_cdg, &new_cdg);
                            }
                        }
                    }
                    self.files[*i].path = new_path.clone();
                    self.files[*i].name = new_path
                        .file_name()
                        .map(|n| n.to_string_lossy().into_owned())
                        .unwrap_or_default();
                    done += 1;
                }
                Err(e) => errors.push(format!(
                    "Can't rename file or folder {}.\r\nError message: {}",
                    f.name, e
                )),
            }
        }

        if done > 0 {
            self.undo_stack.push(batch);
            self.say(format!("Renamed {done} file(s)."));
        } else if errors.is_empty() {
            self.warn("Nothing to do!");
        }
        if !errors.is_empty() {
            let shown: Vec<String> = errors.iter().take(3).cloned().collect();
            let more = errors.len().saturating_sub(shown.len());
            let mut msg = shown.join("\n");
            if more > 0 {
                msg.push_str(&format!("\n...and {more} more"));
            }
            self.warn(msg);
        }
    }

    /// Rename a folder using the folder mask. Only the folder name is
    /// changed; the mask is never allowed to create a subpath.
    pub fn apply_folder_mask(&mut self, target: &Path, mask_text: &str) {
        let Some(row) = data::read_folder_row(target) else {
            self.warn(format!("Could not read folder \"{}\".", target.display()));
            return;
        };
        let opts = mask::RenameOptions {
            case: mask::Case::from_index(self.rename_case),
            case_enabled: self.rename_case_enabled,
            replace_spaces_with_underscores: self.replace_spaces,
            remove_leading_zero_in_disc: self.remove_leading_zero_disc,
        };
        let Some(stem) = mask::build_new_name(&row, mask_text, 1, 1, &opts) else {
            self.warn("The folder mask did not produce a name for this folder.");
            return;
        };
        // A folder name must stay a single path component.
        let component = Path::new(&stem)
            .file_name()
            .map(|s| s.to_string_lossy().into_owned())
            .unwrap_or_default();
        let component = component
            .trim()
            .trim_end_matches(|c| c == '.' || c == ' ')
            .to_string();
        if component.is_empty() || component == "." || component == ".." {
            self.warn("The folder mask produced an empty or invalid folder name.");
            return;
        }
        if component.contains('/') || component.contains('\\') {
            self.warn("The folder mask must produce a single folder name, not a path.");
            return;
        }

        let Some(parent) = target.parent() else {
            self.warn("That folder cannot be renamed.");
            return;
        };
        let new_path = parent.join(&component);
        if new_path == target {
            self.say("The folder name already matches the mask.");
            return;
        }
        if new_path.exists() {
            self.warn(format!(
                "Can't rename \"{}\" to \"{}\": a file or folder with that name already exists.",
                target.display(),
                new_path.display()
            ));
            return;
        }

        if let Err(err) = std::fs::rename(target, &new_path) {
            self.warn(format!("Can't rename folder: {err}"));
            return;
        }

        // Keep the UI pointed at the renamed folder, including the case
        // where the folder currently open or a selected root was renamed.
        let renamed_open = self.folder.as_deref() == Some(target);
        if self.folder.as_ref().is_some_and(|p| p.starts_with(target)) {
            if let Ok(tail) = self.folder.as_ref().unwrap().strip_prefix(target) {
                self.folder = Some(new_path.join(tail));
            }
        }
        if self.tree_selected.as_ref().is_some_and(|p| p.starts_with(target)) {
            if let Ok(tail) = self.tree_selected.as_ref().unwrap().strip_prefix(target) {
                self.tree_selected = Some(new_path.join(tail));
            }
        }
        self.roots = self
            .roots
            .iter()
            .map(|p| {
                if p.starts_with(target) {
                    p.strip_prefix(target)
                        .ok()
                        .map(|tail| new_path.join(tail))
                        .unwrap_or_else(|| p.clone())
                } else {
                    p.clone()
                }
            })
            .collect();
        self.expanded = self
            .expanded
            .drain()
            .map(|(p, v)| {
                let p = if p.starts_with(target) {
                    p.strip_prefix(target)
                        .ok()
                        .map(|tail| new_path.join(tail))
                        .unwrap_or(p)
                } else {
                    p
                };
                (p, v)
            })
            .collect();
        self.folder_children = self
            .folder_children
            .drain()
            .map(|(p, kids)| {
                let p = if p.starts_with(target) {
                    p.strip_prefix(target)
                        .ok()
                        .map(|tail| new_path.join(tail))
                        .unwrap_or(p)
                } else {
                    p
                };
                let kids = kids
                    .into_iter()
                    .map(|k| {
                        if k.starts_with(target) {
                            k.strip_prefix(target)
                                .ok()
                                .map(|tail| new_path.join(tail))
                                .unwrap_or(k)
                        } else {
                            k
                        }
                    })
                    .collect();
                (p, kids)
            })
            .collect();
        self.expanded_rows = self
            .expanded_rows
            .drain()
            .map(|(p, rows)| {
                let p = if p.starts_with(target) {
                    p.strip_prefix(target)
                        .ok()
                        .map(|tail| new_path.join(tail))
                        .unwrap_or(p)
                } else {
                    p
                };
                (p, rows)
            })
            .collect();

        // Update loaded rows so the list stays coherent even before reload.
        for f in &mut self.files {
            if f.path.starts_with(target) {
                if let Ok(tail) = f.path.strip_prefix(target) {
                    f.path = new_path.join(tail);
                    f.name = f
                        .path
                        .file_name()
                        .map(|n| n.to_string_lossy().into_owned())
                        .unwrap_or_else(|| f.name.clone());
                }
            }
        }
        self.address = self
            .folder
            .as_ref()
            .map(|p| p.display().to_string())
            .unwrap_or_default();

        if renamed_open {
            self.load_folder(&new_path);
        } else if let Some(folder) = self.folder.clone() {
            self.load_folder(&folder);
        } else {
            self.say(format!("Renamed folder to \"{}\".", component));
        }
    }
}

/// The Filters toolbar's match rule. The original's help file
/// (the original help file, 0210_filters.htm) documents the patterns:
/// "b*" finds all values starting with "b", "*text*" finds values
/// containing "text", "*text" finds values ending with "text".
/// What a filter field holds (see `App::filter_value`). No numeric
/// variant: the decompile proves the engine never reads a numeric
/// rating field (+0xc4 has no case in sub_8413fc or sub_83d600), so
/// every stored field is matched as text.
#[derive(Clone, Debug)]
pub enum FilterValue {
    Text(String),
    Flag(bool),
}

/// "5" + "12" -> "5/12": the original's track and disc fields can carry
/// their total after a '/' (the %6 token drops it at 0xca0386).
fn with_total(value: &str, total: &str) -> String {
    if total.is_empty() {
        value.to_string()
    } else {
        format!("{value}/{total}")
    }
}

/// sub_640954 @ 0x640954: h:mm:ss — hours are omitted when zero, minutes
/// and seconds are always two digits ("00:"/"00"). The rename engine
/// additionally swaps ':' for '-'; the filter does not.
fn play_time_hmmss(secs_f: f64) -> String {
    let secs = secs_f.round() as u64;
    let h = secs / 3600;
    let m = (secs % 3600) / 60;
    let s = secs % 60;
    let mut out = String::new();
    if h != 0 {
        out.push_str(&format!("{h:02}:"));
    }
    out.push_str(&format!("{m:02}:{s:02}"));
    out
}

/// The original's filter matching, decompiled from the tail of
/// sub_8413fc @ 0x8413fc: the field value and the typed text both go
/// through sub_40ae48 (which only replaces a nil string with the empty
/// default) and are handed to **PathMatchSpecW**. That means:
///
/// - `*` and `?` are wildcards; matching is case-insensitive.
/// - A pattern without wildcards must match the WHOLE value — a bare
///   word is an exact match, not "contains".
/// - Several patterns may be given separated with `;` (PathMatchSpec
///   semantics): any one matching is enough.
/// - An empty pattern never reaches PathMatchSpecW: the branch at
///   0x84177x keeps only files whose field is empty (so "Filter!" with
///   an empty box finds files that are missing the selected field).
pub fn filter_match(value: &str, pattern: &str) -> bool {
    let pattern = pattern.trim();
    if pattern.is_empty() {
        return value.trim().is_empty();
    }
    pattern.split(';').any(|spec| {
        let spec = spec.trim();
        if spec.is_empty() {
            return glob_match(value, spec);
        }
        if spec.contains('*') || spec.contains('?') {
            // Explicit wildcards keep the PathMatchSpec semantics.
            glob_match(value, spec)
        } else {
            // A bare word matches anywhere in the value, so typing a
            // partial word ("tara clerkin tri") finds the field while
            // typing instead of only on the complete value.
            value.to_lowercase().contains(&spec.to_lowercase())
        }
    })
}

/// One PathMatchSpec spec against one value: whole-value match,
/// case-insensitive, `*` (any run) and `?` (one char).
fn glob_match(value: &str, spec: &str) -> bool {
    let v: Vec<char> = value.to_lowercase().chars().collect();
    let p: Vec<char> = spec.trim().to_lowercase().chars().collect();
    let (mut vi, mut pi) = (0usize, 0usize);
    let (mut star, mut mark) = (usize::MAX, 0usize);
    while vi < v.len() {
        if pi < p.len() && (p[pi] == '?' || p[pi] == v[vi]) {
            vi += 1;
            pi += 1;
        } else if pi < p.len() && p[pi] == '*' {
            star = pi;
            mark = vi;
            pi += 1;
        } else if star != usize::MAX {
            pi = star + 1;
            mark += 1;
            vi = mark;
        } else {
            return false;
        }
    }
    while pi < p.len() && p[pi] == '*' {
        pi += 1;
    }
    pi == p.len()
}

#[cfg(test)]
pub(crate) static ROOTS_TEST_LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());

#[cfg(test)]
pub(crate) fn roots_test_lock() -> std::sync::MutexGuard<'static, ()> {
    ROOTS_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner())
}

#[cfg(test)]
mod tests {
    use super::filter_match;
    use crate::data::Field;
    use crate::ui::{App, FileWrite, SaveJob};

    /// A background save refreshes the album (folder) row aggregate above
    /// the changed files, so the list shows the new genre instead of the
    /// stale pre-save value.
    #[test]
    fn background_save_refreshes_album_row_aggregate() {
        use crate::ui::App as AppAlias;
        let root = std::env::temp_dir().join("tagrename-folder-refresh-test");
        let album_a = root.join("Artist").join("Album A");
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(&album_a).unwrap();
        std::fs::create_dir_all(root.join("Artist").join("Album B")).unwrap();
        for (dir, name) in [
            (&album_a, "1 - One.wav"),
            (&album_a, "2 - Two.wav"),
            (&root.join("Artist").join("Album B"), "3 - Three.wav"),
        ] {
            std::fs::write(dir.join(name), silent_wav(1)).unwrap();
        }

        let mut app = AppAlias::new();
        app.search_subfolders = true;
        app.load_folder(&root);
        let mut guard = 0;
        while app.loading.is_some() {
            app.poll_loading();
            app.poll_expanding();
            app.poll_saving();
            std::thread::sleep(std::time::Duration::from_millis(2));
            guard += 1;
            assert!(guard < 10000, "scan did not settle");
        }
        // Expand the artist folder so the album row exists.
        app.toggle_row_expand(0);
        let mut guard = 0;
        while app.expanding.is_some() {
            app.poll_expanding();
            std::thread::sleep(std::time::Duration::from_millis(2));
            guard += 1;
            assert!(guard < 10000, "artist expansion did not settle");
        }
        let Some(album_row) = app
            .files
            .iter()
            .position(|f| f.is_dir && f.path == album_a)
        else {
            panic!("album row not found after expansion");
        };
        assert_eq!(app.files[album_row].fields.genre, "", "no genres yet");
        app.toggle_row_expand(album_row);
        let mut guard = 0;
        while app.expanding.is_some() {
            app.poll_expanding();
            std::thread::sleep(std::time::Duration::from_millis(2));
            guard += 1;
            assert!(guard < 10000, "expansion did not settle");
        }

        // Write a genre onto one file of Album A in the background.
        let one_index = app
            .files
            .iter()
            .position(|f| f.name == "1 - One.wav")
            .expect("file row present");
        app.start_save(
            "test".to_string(),
            vec![SaveJob {
                index: one_index,
                path: app.files[one_index].path.clone(),
                keep_cover: false,
                ops: vec![FileWrite::SaveFields {
                    fields: {
                        let mut f = app.files[one_index].fields.clone();
                        f.set(Field::Genre, "Whitelist");
                        f
                    },
                    checked: vec![Field::Genre],
                }],
            }],
            |_done| "done".to_string(),
        );
        guard = 0;
        while app.saving.is_some() {
            app.poll_saving();
            std::thread::sleep(std::time::Duration::from_millis(2));
            guard += 1;
            assert!(guard < 10000, "save did not settle");
        }

        assert_eq!(
            app.files[album_row].fields.genre, "Whitelist",
            "the album row's aggregate must reflect the saved genre"
        );
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn filter_documented_examples() {
        // The exact examples from the original's help file.
        assert!(filter_match("beautiful day", "b*"));
        assert!(!filter_match("ambient day", "b*"));
        assert!(filter_match("some text here", "*text*"));
        assert!(!filter_match("some txet here", "*text*"));
        assert!(filter_match("the text", "*text"));
        assert!(!filter_match("the text book", "*text"));
    }

    #[test]
    fn filter_matches_pathmatchspec_semantics() {
        // PathMatchSpecW wildcards stay, and matching is case-
        // insensitive. Tag:Rename loosens bare words to a contains-
        // match so partial typing finds the field.
        assert!(filter_match("beautiful day", "beautiful day"));
        assert!(filter_match("beautiful day", "day"));
        assert!(filter_match("Tara Clerkin Trio", "tara clerkin tri"));
        assert!(filter_match("Beautiful Day", "beautiful day"));
        // '?' is a single-character wildcard.
        assert!(filter_match("day1", "day?"));
        assert!(!filter_match("day12", "day?"));
        // Several specs may be separated with ';'.
        assert!(filter_match("ambient day", "b*;a*"));
        assert!(!filter_match("ambient day", "b*;c*"));
        // An empty pattern selects files whose field is empty
        // (0x84177x compares the trimmed value with '').
        assert!(filter_match("", ""));
        assert!(filter_match("  ", ""));
        assert!(!filter_match("value", ""));
        // '*' alone matches anything non-empty.
        assert!(filter_match("anything", "*"));
        // Multiple stars behave like the usual glob.
        assert!(filter_match("a hard day's night", "a*day*night"));
        assert!(!filter_match("a hard day's night", "a*night*day"));
    }

    /// A row toggle clicked inside the paint pass is queued by path and
    /// only applied when asked - the list cannot change mid-frame.
    #[test]
    fn row_toggle_from_paint_is_queued_until_applied() {
        let _roots = super::roots_test_lock();
        let root = std::env::temp_dir().join("tagrename_toggle_queue_test");
        let _ = std::fs::remove_dir_all(&root);
        let album = root.join("Artist/Album [2019]");
        std::fs::create_dir_all(&album).unwrap();
        for n in 0..3 {
            std::fs::write(album.join(format!("0{n} - song.wav")), silent_wav(1)).unwrap();
        }
        let mut app = super::App::new();
        app.roots.clear();
        app.search_subfolders = true;
        app.load_folder(&root);
        settle(&mut app);
        let base = app.files.len();

        let artist = app.files.iter().position(|f| f.is_dir).unwrap();
        app.queue_row_toggle(artist);
        assert!(app.pending_row_toggle.is_some(), "queued by path");
        assert_eq!(app.files.len(), base, "nothing changed while queued");

        app.apply_pending_row_toggle();
        assert!(app.pending_row_toggle.is_none());
        assert!(app.files.len() > base, "the queued toggle applied");
        let _ = std::fs::remove_dir_all(&root);
    }

    /// The reported bug: with a column sort active, an album's tracks
    /// sorted before the album row itself (file names start with
    /// digits), so the tracks showed outside their album folders and
    /// the album rows ended up childless. Children must stay under
    /// their folder in every sort, and follow the sort's order within.
    #[test]
    fn sorting_keeps_tracks_under_their_albums() {
        let _roots = super::roots_test_lock();
        let root = std::env::temp_dir().join("tagrename_sort_hug_test");
        let _ = std::fs::remove_dir_all(&root);
        // Album names start with letters; track names with digits, so a
        // file-name sort puts every track before every album row.
        for artist in ["Artist A", "Artist B"] {
            let album = root.join(artist).join("Zebra Album [2019]");
            std::fs::create_dir_all(&album).unwrap();
            std::fs::write(album.join("05 - one.wav"), silent_wav(1)).unwrap();
            std::fs::write(album.join("06 - two.wav"), silent_wav(1)).unwrap();
            std::fs::write(album.join("07 - three.wav"), silent_wav(1)).unwrap();
        }

        let mut app = super::App::new();
        app.roots.clear();
        app.search_subfolders = true;
        app.load_folder(&root);
        settle(&mut app);
        // Expand both artists and their albums.
        for artist in ["Artist A", "Artist B"] {
            let i = app
                .files
                .iter()
                .position(|f| f.is_dir && f.name == artist)
                .unwrap();
            app.toggle_row_expand(i);
            let album_path = root.join(artist).join("Zebra Album [2019]");
            let a = app
                .files
                .iter()
                .position(|f| f.is_dir && f.path == album_path)
                .unwrap();
            app.toggle_row_expand(a);
        }
        // Sort by File Name, ascending — the reported case.
        app.sort = Some((crate::ui::SortColumn::Name, true));
        let visible = app.visible_rows();
        let order: Vec<String> = visible
            .iter()
            .map(|&i| app.files[i].name.clone())
            .collect();

        // No track stands alone at the top: the list starts with the
        // artist/album rows, and each album keeps its tracks beneath it.
        assert!(
            !order.first().map(|n| n.starts_with("05 -")).unwrap_or(false),
            "the list starts with orphaned tracks: {:?}",
            &order[..order.len().min(6)]
        );
        // Each album appears before its own three tracks, and the three
        // tracks are consecutive (in file-name order).
        for album_name in ["Zebra Album [2019]"] {
            let album_pos = order.iter().position(|n| n == album_name).unwrap();
            let track_positions: Vec<usize> = order
                .iter()
                .enumerate()
                .filter(|(_, n)| n.starts_with("05 -") || n.starts_with("06 -") || n.starts_with("07 -"))
                .map(|(i, _)| i)
                .collect();
            assert_eq!(track_positions.len(), 6, "six tracks across two albums");
            for tp in track_positions {
                assert!(
                    tp > album_pos,
                    "a track appeared before an album row: {:?}",
                    order
                );
            }
        }
        let _ = std::fs::remove_dir_all(&root);
    }

    /// The reported bug: after writing tags, tracks from one album show
    /// under another artist, and an album's tracks appear duplicated
    /// (10 tracks shown as 20); a later save then writes the wrong
    /// release's tags. This walks the whole flow: scan, expand, save,
    /// collapse, re-expand, save another album - asserting row
    /// integrity (unique paths, children under the right parents) and
    /// that each write lands on the right files.
    #[test]
    fn saves_keep_row_integrity_across_expand_and_save() {
        let _roots = super::roots_test_lock();
        let root = std::env::temp_dir().join("tagrename_save_integrity_test");
        let _ = std::fs::remove_dir_all(&root);
        let make = |artist: &str, genre: &str| {
            let album = root.join(artist).join("Album [2019]");
            std::fs::create_dir_all(&album).unwrap();
            for n in 1..=3 {
                let p = album.join(format!("0{n} - {}.wav", artist));
                std::fs::write(&p, silent_wav(1)).unwrap();
                // tag the genre so saves change something
                let _ = genre;
            }
            album
        };
        make("Artist A", "Techno");
        make("Artist B", "House");

        let mut app = super::App::new();
        app.roots.clear();
        app.search_subfolders = true;
        app.load_folder(&root);
        settle(&mut app);

        // Expand Artist A (instant from the scan cache), then its album.
        let artist_a = app.files.iter().position(|f| f.is_dir && f.name == "Artist A").unwrap();
        app.toggle_row_expand(artist_a);
        let album_a = app.files.iter().position(|f| f.is_dir && f.name == "Album [2019]").unwrap();
        app.toggle_row_expand(album_a);
        let integrity = |app: &super::App| -> Result<(), String> {
            let mut seen = std::collections::BTreeSet::new();
            for f in &app.files {
                if !seen.insert(f.path.clone()) {
                    return Err(format!("duplicate row: {}", f.path.display()));
                }
            }
            Ok(())
        };
        integrity(&app).unwrap();

        // Save a genre onto one of Artist A's tracks, as the editor does.
        let track_i = app
            .files
            .iter()
            .position(|f| !f.is_dir && f.path.starts_with(root.join("Artist A")))
            .unwrap();
        let track_path = app.files[track_i].path.clone();
        let mut fields = app.files[track_i].fields.clone();
        fields.set(crate::data::Field::Genre, "Techno");
        let checked: Vec<crate::data::Field> = vec![crate::data::Field::Genre];
        app.start_save(
            "Saving 1 file(s)...".to_string(),
            vec![super::SaveJob {
                index: track_i,
                path: track_path.clone(),
                keep_cover: false,
                ops: vec![super::FileWrite::SaveFields { fields, checked }],
            }],
            |_| "Saved.".to_string(),
        );
        settle_save(&mut app);
        integrity(&app).unwrap();

        // Collapse and re-expand; rows stay unique and in place.
        app.toggle_row_expand(artist_a);
        integrity(&app).unwrap();
        app.toggle_row_expand(artist_a);
        integrity(&app).unwrap();

        // The written tag landed on the right file.
        let reread = super::data::read_file(&track_path).unwrap();
        assert_eq!(reread.fields.genre, "Techno");

        // Save Artist B's track afterwards; Artist A's files must be
        // untouched.
        let b_artist = app.files.iter().position(|f| f.is_dir && f.name == "Artist B").unwrap();
        let b_artist_path = app.files[b_artist].path.clone();
        app.toggle_row_expand(b_artist);
        let b_album = app
            .files
            .iter()
            .position(|f| {
                f.is_dir
                    && f.path != b_artist_path
                    && f.path.starts_with(&b_artist_path)
            })
            .unwrap();
        app.toggle_row_expand(b_album);
        let b_i = app
            .files
            .iter()
            .position(|f| !f.is_dir && f.path.starts_with(root.join("Artist B")))
            .unwrap();
        let b_path = app.files[b_i].path.clone();
        let mut b_fields = app.files[b_i].fields.clone();
        b_fields.set(crate::data::Field::Genre, "House");
        app.start_save(
            "Saving 1 file(s)...".to_string(),
            vec![super::SaveJob {
                index: b_i,
                path: b_path.clone(),
                keep_cover: false,
                ops: vec![super::FileWrite::SaveFields {
                    fields: b_fields,
                    checked: vec![crate::data::Field::Genre],
                }],
            }],
            |_| "Saved.".to_string(),
        );
        settle_save(&mut app);
        integrity(&app).unwrap();
        let a_check = super::data::read_file(&track_path).unwrap();
        assert_eq!(a_check.fields.genre, "Techno", "Artist A's tag untouched");
        let b_check = super::data::read_file(&b_path).unwrap();
        assert_eq!(b_check.fields.genre, "House");
        let _ = std::fs::remove_dir_all(&root);
    }

    /// The reported misdirect: Edit Selected Tags on a ticked folder
    /// used to append the folder's files into the visible list, where
    /// they stayed ticked and silently joined a later edit. Now the
    /// editor targets the gathered files directly and the list is left
    /// exactly as it was.
    #[test]
    fn folder_gather_leaves_the_list_alone() {
        let _roots = super::roots_test_lock();
        let root = std::env::temp_dir().join("tagrename_gather_test");
        let _ = std::fs::remove_dir_all(&root);
        for artist in ["Artist A", "Artist B"] {
            let album = root.join(artist).join("Album [2019]");
            std::fs::create_dir_all(&album).unwrap();
            std::fs::write(album.join("01 - one.wav"), silent_wav(1)).unwrap();
            std::fs::write(album.join("02 - two.wav"), silent_wav(1)).unwrap();
        }

        let mut app = super::App::new();
        app.roots.clear();
        app.search_subfolders = true;
        app.load_folder(&root);
        settle(&mut app);
        let base_len = app.files.len();
        assert_eq!(base_len, 2, "the two artist rows");

        // Tick Artist B's folder row and open the editor: its files
        // become the editor's targets, the list gains nothing.
        let b = app.files.iter().position(|f| f.is_dir && f.name == "Artist B").unwrap();
        app.checked[b] = true;
        app.open_tag_editor();
        assert!(app.dlg.tag_editor.is_some());
        assert_eq!(app.files.len(), base_len, "the list gained no rows");
        assert!(app.checked[b] == false, "the folder tick was consumed");
        let ed = app.dlg.tag_editor.take().unwrap();
        assert!(ed.gathered, "a gathered session");
        let mut b_paths: Vec<std::path::PathBuf> =
            ed.paths.iter().map(|p| p.clone()).collect();
        b_paths.sort();
        assert!(b_paths.iter().all(|p| p.starts_with(root.join("Artist B"))), "the targets are Artist B's files");
        assert_eq!(b_paths.len(), 2);

        // Close; a later session for Artist A sees only A's files.
        let a = app.files.iter().position(|f| f.is_dir && f.name == "Artist A").unwrap();
        app.checked[a] = true;
        app.open_tag_editor();
        let ed = app.dlg.tag_editor.take().unwrap();
        assert!(
            ed.paths.iter().all(|p| p.starts_with(root.join("Artist A"))),
            "no leftover targets from the earlier session"
        );
        assert_eq!(ed.paths.len(), 2);
        app.dlg.tag_editor = None;
        assert_eq!(app.files.len(), base_len);
        let _ = std::fs::remove_dir_all(&root);
    }

    /// A save started while another is writing queues up and applies
    /// afterwards, in order - editing while a save streams works, and
    /// each write still lands on its own file.
    #[test]
    fn second_save_queues_and_applies_in_order() {
        let _roots = super::roots_test_lock();
        let root = std::env::temp_dir().join("tagrename_save_queue_test");
        let _ = std::fs::remove_dir_all(&root);
        let album = root.join("Artist/Album [2019]");
        std::fs::create_dir_all(&album).unwrap();
        std::fs::write(album.join("01 - a.wav"), silent_wav(1)).unwrap();
        std::fs::write(album.join("02 - b.wav"), silent_wav(1)).unwrap();

        let mut app = super::App::new();
        app.roots.clear();
        app.load_folder(&album);
        settle(&mut app);
        let a_i = app.files.iter().position(|f| f.name.starts_with("01")).unwrap();
        let b_i = app.files.iter().position(|f| f.name.starts_with("02")).unwrap();
        let a_path = app.files[a_i].path.clone();
        let b_path = app.files[b_i].path.clone();

        let save_job = |app: &super::App, i: usize, path: &std::path::Path, genre: &str| super::SaveJob {
            index: i,
            path: path.to_path_buf(),
            keep_cover: false,
            ops: vec![super::FileWrite::SaveFields {
                fields: {
                    let mut f = app.files[i].fields.clone();
                    f.set(crate::data::Field::Genre, genre);
                    f
                },
                checked: vec![crate::data::Field::Genre],
            }],
        };
        // Start the first save, then immediately the second: queued.
        app.start_save("Saving a...".to_string(), vec![save_job(&app, a_i, &a_path, "Techno")], |_| "Saved a.".to_string());
        app.start_save("Saving b...".to_string(), vec![save_job(&app, b_i, &b_path, "House")], |_| "Saved b.".to_string());
        assert!(app.saving.is_some(), "the first save runs");
        assert_eq!(app.pending_saves.len(), 1, "the second save queued");
        settle_save(&mut app);
        assert!(app.pending_saves.is_empty(), "the queue drains");
        let a = super::data::read_file(&a_path).unwrap();
        let b = super::data::read_file(&b_path).unwrap();
        assert_eq!(a.fields.genre, "Techno");
        assert_eq!(b.fields.genre, "House");
        let _ = std::fs::remove_dir_all(&root);
    }

    /// The exact reported bug: the tag editor sits open while the row
    /// list rebuilds (another save streaming in, folders toggled), and
    /// the row the editor was opened on shifts position. The write must
    /// follow the file, not the list slot — otherwise the next
    /// release's tags land on the previous release's files.
    #[test]
    fn editor_save_follows_paths_after_list_shift() {
        let _roots = super::roots_test_lock();
        let root = std::env::temp_dir().join("tagrename_editor_shift_test");
        let _ = std::fs::remove_dir_all(&root);
        let album = root.join("Artist/Album [2019]");
        std::fs::create_dir_all(&album).unwrap();
        std::fs::write(album.join("01 - a.wav"), silent_wav(1)).unwrap();
        std::fs::write(album.join("02 - b.wav"), silent_wav(1)).unwrap();
        std::fs::write(album.join("03 - c.wav"), silent_wav(1)).unwrap();

        let mut app = super::App::new();
        app.roots.clear();
        app.load_folder(&album);
        settle(&mut app);
        // Focus the second file and open the single-file editor on it.
        app.focused = Some(1);
        let mut ed = crate::ui_tageditor::TagEditor::open_focused(&mut app);
        let target_path = app.files[1].path.clone();
        assert!(target_path.ends_with("02 - b.wav"));

        // The list shifts (a row is inserted ahead, as a rebuild or a
        // streaming save's refresh can): the editor's captured index now
        // points at a different row.
        app.files.insert(0, app.files[2].clone());
        app.checked.insert(0, false);

        ed.values.set(crate::data::Field::Genre, "Techno");
        crate::ui_tageditor::save_current(&mut app, &mut ed);
        // The frame drain: queued editor results become save jobs.
        for r in app.dlg.take_results() {
            crate::ui_tageditor::apply_result(&mut app, r);
        }
        settle_save(&mut app);

        // The intended file got the tag; the shifted-in row did not.
        let b = super::data::read_file(&target_path).unwrap();
        assert_eq!(b.fields.genre, "Techno", "the edited file got the tag");
        let a_path = album.join("01 - a.wav");
        let a = super::data::read_file(&a_path).unwrap();
        assert_ne!(a.fields.genre, "Techno", "no tag leaked to the wrong file");
        let _ = std::fs::remove_dir_all(&root);
    }

    /// Wait for a background folder scan to finish and apply it.
    fn settle(app: &mut super::App) {
        let mut guard = 0;
        while app.loading.is_some() {
            app.poll_loading();
            app.poll_expanding();
            app.poll_saving();
            std::thread::sleep(std::time::Duration::from_millis(2));
            guard += 1;
            assert!(guard < 10000, "scan did not settle");
        }
    }

    /// Wait for background tag writes to finish and apply.
    fn settle_save(app: &mut super::App) {
        let mut guard = 0;
        while app.saving.is_some() {
            app.poll_loading();
            app.poll_expanding();
            app.poll_saving();
            std::thread::sleep(std::time::Duration::from_millis(2));
            guard += 1;
            assert!(guard < 10000, "save did not settle");
        }
    }

    /// Toggling Flat File Search and back must not rescan: both views
    /// come from the one scan's cache, and the file set is the same.
    #[test]
    fn flat_toggle_swaps_views_without_rescanning() {
        let _roots = super::roots_test_lock();
        let root = std::env::temp_dir().join("tagrename_flat_toggle_test");
        let _ = std::fs::remove_dir_all(&root);
        let album_a = root.join("Artist A");
        let album_b = root.join("Artist B");
        std::fs::create_dir_all(&album_a).unwrap();
        std::fs::create_dir_all(&album_b).unwrap();
        std::fs::write(album_a.join("01 - one.wav"), silent_wav(1)).unwrap();
        std::fs::write(album_a.join("02 - two.wav"), silent_wav(1)).unwrap();
        std::fs::write(album_b.join("01 - three.wav"), silent_wav(1)).unwrap();

        let mut app = super::App::new();
        app.roots.clear();
        app.search_subfolders = true;
        app.load_folder(&root);
        settle(&mut app);
        let tree_files: Vec<std::path::PathBuf> = app.files.iter().map(|f| f.path.clone()).collect();
        assert!(app.files.iter().any(|f| f.is_dir), "tree view has folder rows");
        let tree_len = app.files.len();

        // Tick Flat File Search: instant, no scan started.
        app.flat_file_search = true;
        app.apply_flat_toggle(&root);
        assert!(app.loading.is_none(), "flat swap must not start a scan");
        assert!(app.files.iter().all(|f| !f.is_dir), "flat view has only files");
        assert_eq!(app.files.len(), 3, "every music file, once");
        let flat_files: Vec<std::path::PathBuf> = app.files.iter().map(|f| f.path.clone()).collect();
        let mut cache_files: Vec<std::path::PathBuf> = app
            .children_cache
            .values()
            .flatten()
            .filter(|f| !f.is_dir)
            .map(|f| f.path.clone())
            .collect();
        cache_files.sort();
        let mut flat_sorted = flat_files.clone();
        flat_sorted.sort();
        assert_eq!(flat_sorted, cache_files, "flat rows come from the same scan");

        // Untick: back to the tree, same rows, no scan.
        app.flat_file_search = false;
        app.apply_flat_toggle(&root);
        assert!(app.loading.is_none(), "tree swap must not start a scan");
        assert_eq!(app.files.len(), tree_len);
        assert!(app.files.iter().any(|f| f.is_dir));
        let _ = std::fs::remove_dir_all(&root);
    }

    /// Unticking Flat File Search while a scan is running cancels it and
    /// restores the previous view from the cache instead of rescanning.
    #[test]
    fn toggling_mid_scan_stops_it() {
        let _roots = super::roots_test_lock();
        let root = std::env::temp_dir().join("tagrename_toggle_cancel_test");
        let _ = std::fs::remove_dir_all(&root);
        let album = root.join("Artist");
        std::fs::create_dir_all(&album).unwrap();
        for n in 0..4 {
            std::fs::write(album.join(format!("0{n} - song.wav")), silent_wav(1)).unwrap();
        }
        let mut app = super::App::new();
        app.roots.clear();
        app.search_subfolders = true;
        app.load_folder(&root);
        settle(&mut app);
        let tree_len = app.files.len();

        // Refresh with the flat tick on starts a genuine rescan; the
        // cache from the first scan stays valid (same folder).
        app.flat_file_search = true;
        app.load_folder(&root);
        assert!(app.loading.is_some(), "a real scan is running");
        app.flat_file_search = false;
        app.apply_flat_toggle(&root);
        assert!(app.loading.is_none(), "unticking stopped the scan");
        assert_eq!(app.files.len(), tree_len, "tree view restored from cache");
        assert!(app.files.iter().any(|f| f.is_dir));
        let _ = std::fs::remove_dir_all(&root);
    }


    /// A folder row deletes with everything inside it (music files,
    /// artwork, .nfo leftovers), like a file manager.
    #[test]
    fn deleting_a_folder_removes_its_contents() {
        let _roots = super::roots_test_lock();
        let root = std::env::temp_dir().join("tagrename_delete_folder_test");
        let _ = std::fs::remove_dir_all(&root);
        let artist = root.join("Human League");
        let album = artist.join("Album [1981]");
        std::fs::create_dir_all(&album).unwrap();
        std::fs::write(album.join("01 - song.wav"), silent_wav(1)).unwrap();
        std::fs::write(artist.join("artist.nfo"), b"nfo").unwrap();
        std::fs::write(artist.join("folder.jpg"), b"jpg").unwrap();

        let mut app = super::App::new();
        app.roots.clear();
        app.search_subfolders = true;
        app.load_folder(&root);
        settle(&mut app);
        let artist_i = app
            .files
            .iter()
            .position(|f| f.is_dir && f.name == "Human League")
            .expect("artist row listed");
        app.delete_files(&[artist_i]);
        assert!(
            !artist.exists(),
            "the artist folder and its contents are gone from disk"
        );
        assert!(
            !app.files.iter().any(|f| f.name == "Human League"),
            "the row is gone from the list"
        );
        let _ = std::fs::remove_dir_all(&root);
    }

    /// A minimal silent mono 16-bit 44.1 kHz WAV (RIFF), which lofty can
    /// read like any real music file.
    fn silent_wav(secs: u32) -> Vec<u8> {
        let samples = 44_100 * secs;
        let data_len = samples * 2;
        let mut out = Vec::new();
        out.extend_from_slice(b"RIFF");
        out.extend_from_slice(&(36 + data_len).to_le_bytes());
        out.extend_from_slice(b"WAVEfmt ");
        out.extend_from_slice(&16u32.to_le_bytes());
        out.extend_from_slice(&1u16.to_le_bytes()); // PCM
        out.extend_from_slice(&1u16.to_le_bytes()); // mono
        out.extend_from_slice(&44_100u32.to_le_bytes());
        out.extend_from_slice(&88_200u32.to_le_bytes()); // byte rate
        out.extend_from_slice(&2u16.to_le_bytes()); // block align
        out.extend_from_slice(&16u16.to_le_bytes()); // bits
        out.extend_from_slice(b"data");
        out.extend_from_slice(&data_len.to_le_bytes());
        out.resize(out.len() + data_len as usize, 0);
        out
    }

    /// Adding a library root is ONLY a tree operation: no files are read,
    /// no subfolder search is switched on. Selecting a child folder then
    /// loads just that folder's music — /mnt/pool/Music/Music holds
    /// ~20,000 songs in ~1,000 artist folders.
    #[test]
    fn masks_survive_a_restart() {
        super::save_masks(
            "%2 - %1\\%7",
            "%1.%2",
            "%1",
            &["%1 - %2".to_string(), "%4 %3".to_string()],
        );
        let (rename, f2t, folder, saved) = super::load_masks().expect("masks file is read back");
        assert_eq!(rename, "%2 - %1\\%7");
        assert_eq!(f2t, "%1.%2");
        assert_eq!(folder, "%1");
        assert_eq!(saved, vec!["%1 - %2".to_string(), "%4 %3".to_string()]);
    }

    #[test]
    fn adding_a_root_does_not_read_music_until_a_child_is_selected() {
        let _roots = super::roots_test_lock();
        let root = std::env::temp_dir().join("tagrename_scan_test");
        let _ = std::fs::remove_dir_all(&root);
        let sub = root.join("Artist One");
        std::fs::create_dir_all(&sub).unwrap();
        std::fs::write(sub.join("song a.wav"), silent_wav(1)).unwrap();
        std::fs::write(sub.join("song b.wav"), silent_wav(2)).unwrap();

        let mut app = super::App::new();
        app.roots.clear();
        app.add_root(&root);
        assert_eq!(app.roots, vec![root.clone()]);
        assert!(super::load_roots().contains(&root), "an added root is saved for the next start");
        assert!(!app.expanded.get(&root).copied().unwrap_or(false), "a new root starts collapsed");
        assert!(!app.search_subfolders, "adding a root must not search subfolders");
        assert!(app.loading.is_none(), "adding a root must not start a scan");
        assert!(app.files.is_empty(), "the file list must be left alone");

        // With the box off, a parent/artist folder with no music of its
        // own must load nothing — no folder rows, no files.
        app.load_folder(&root);
        settle(&mut app);
        assert!(app.files.is_empty(), "an artist folder loads nothing when Search Subfolders is off");
        assert!(!app.search_subfolders, "no automatic recursive reload");
        assert_eq!(app.folder.as_deref(), Some(root.as_path()));

        // Ticking the box lists the album folders directly under it.
        app.search_subfolders = true;
        app.load_folder(&root);
        settle(&mut app);
        assert_eq!(app.files.len(), 1);
        assert!(app.files[0].is_dir);
        assert_eq!(app.files[0].name, "Artist One");

        // With the box off again, an album folder with songs directly in
        // it still loads its own two songs.
        app.search_subfolders = false;
        app.load_folder(&sub);
        settle(&mut app);
        assert_eq!(app.files.len(), 2);
        assert!(app.files.iter().all(|f| !f.is_dir));
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn removing_a_root_saves_the_removal() {
        let _roots = super::roots_test_lock();
        let root = std::env::temp_dir().join("tagrename_remove_root_test");
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(&root).unwrap();

        let mut app = super::App::new();
        app.roots.clear();
        app.add_root(&root);
        assert!(super::load_roots().contains(&root));

        app.remove_root(&root);
        assert!(app.roots.is_empty());
        assert!(!super::load_roots().contains(&root), "a removed root must not survive a restart");
        assert!(app.hidden_roots.contains(&root));

        // Adding the same location again makes it visible immediately.
        app.add_root(&root);
        assert!(app.roots.contains(&root));
        assert!(app.hidden_roots.is_empty());
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn launching_a_file_loads_its_whole_folder_and_selects_the_file() {
        let root = std::env::temp_dir().join("tagrename_launch_file_test");
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(&root).unwrap();
        let first = root.join("01 - First.wav");
        let second = root.join("02 - Second.wav");
        std::fs::write(&first, silent_wav(1)).unwrap();
        std::fs::write(&second, silent_wav(2)).unwrap();

        let mut app = super::App::new();
        app.open_launch_paths(&[second.clone()]);
        settle(&mut app);

        assert_eq!(app.folder.as_deref(), Some(root.as_path()));
        assert_eq!(app.files.len(), 2, "the other files must still be listed");
        let picked = app.files.iter().position(|f| f.path == second).unwrap();
        assert!(app.checked[picked], "the clicked file is checked");
        assert_eq!(app.focused, Some(picked));
        assert_eq!(app.scroll_row, Some(picked));
        assert!(app.pending_select.is_empty());
        let _ = std::fs::remove_dir_all(&root);
    }

    /// A folder whose own files sit directly inside it (no subfolders)
    /// must not flip the subfolder search on.
    #[test]
    fn folder_with_direct_files_keeps_the_subfolder_option_off() {
        let root = std::env::temp_dir().join("tagrename_scan_flat");
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(&root).unwrap();
        std::fs::write(root.join("song.wav"), silent_wav(1)).unwrap();

        let mut app = super::App::new();
        app.load_folder(&root);
        let mut guard = 0;
        while app.loading.is_some() {
            app.poll_loading();
            app.poll_expanding();
            app.poll_saving();
            std::thread::sleep(std::time::Duration::from_millis(5));
            guard += 1;
            assert!(guard < 4000, "scan did not settle");
        }
        assert!(!app.search_subfolders);
        assert_eq!(app.files.len(), 1);
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn tree_type_ahead_moves_the_highlight_without_loading_files() {
        let root = std::env::temp_dir().join("tagrename_tree_jump_test");
        let _ = std::fs::remove_dir_all(&root);
        for name in ["Alpha", "Beta", "Gamma"] {
            std::fs::create_dir_all(root.join(name)).unwrap();
        }
        let mut app = super::App::new();
        app.roots.clear();
        app.tree_selected = Some(root.join("Alpha"));

        app.jump_tree_letter('b');
        assert_eq!(app.tree_selected.as_deref(), Some(root.join("Beta").as_path()));
        assert_eq!(app.tree_scroll_to.as_deref(), Some(root.join("Beta").as_path()));
        assert!(app.tree_focus, "typing in the tree keeps the tree focused");
        assert!(app.files.is_empty(), "jumping the tree must not read music");

        app.jump_tree_letter('a');
        assert_eq!(app.tree_selected.as_deref(), Some(root.join("Alpha").as_path()), "type-ahead wraps");
        let _ = std::fs::remove_dir_all(&root);
    }
}

#[cfg(test)]
mod hug_tests {
    use super::*;
    use crate::data::Field;

    fn silent_wav(secs: u32) -> Vec<u8> {
        let samples = 44_100 * secs;
        let data_len = samples * 2;
        let mut out = Vec::new();
        out.extend_from_slice(b"RIFF");
        out.extend_from_slice(&(36 + data_len).to_le_bytes());
        out.extend_from_slice(b"WAVEfmt ");
        out.extend_from_slice(&16u32.to_le_bytes());
        out.extend_from_slice(&1u16.to_le_bytes());
        out.extend_from_slice(&1u16.to_le_bytes());
        out.extend_from_slice(&44_100u32.to_le_bytes());
        out.extend_from_slice(&88_200u32.to_le_bytes());
        out.extend_from_slice(&2u16.to_le_bytes());
        out.extend_from_slice(&16u16.to_le_bytes());
        out.extend_from_slice(b"data");
        out.extend_from_slice(&data_len.to_le_bytes());
        out.resize(out.len() + data_len as usize, 0);
        out
    }

    /// Sorting by subfolder count (descending) put expanded album rows at
    /// the bottom, away from their parent folder - reading as "the folder
    /// did not expand". The expanded children must stay adjacent to the
    /// parent row.
    #[test]
    fn sorted_view_keeps_expanded_children_next_to_their_folder() {
        let root = std::env::temp_dir().join("tagrename-hug-test");
        let album_a = root.join("Artist").join("Album A");
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(&album_a).unwrap();
        std::fs::create_dir_all(root.join("Artist").join("Album B")).unwrap();
        for (dir, name) in [
            (&album_a, "1 - One.wav"),
            (&album_a, "2 - Two.wav"),
            (&root.join("Artist").join("Album B"), "3 - Three.wav"),
        ] {
            std::fs::write(dir.join(name), silent_wav(1)).unwrap();
        }

        let mut app = App::new();
        app.search_subfolders = true;
        app.load_folder(&root);
        let mut guard = 0;
        while app.loading.is_some() || app.expanding.is_some() {
            app.poll_loading();
            app.poll_expanding();
            app.poll_saving();
            std::thread::sleep(std::time::Duration::from_millis(2));
            guard += 1;
            assert!(guard < 10000, "scan did not settle");
        }
        // Expand the artist row first: the album rows only exist after
        // the artist folder is expanded.
        app.toggle_row_expand(0);
        guard = 0;
        while app.expanding.is_some() {
            app.poll_expanding();
            std::thread::sleep(std::time::Duration::from_millis(2));
            guard += 1;
            assert!(guard < 10000, "artist expansion did not settle");
        }

        // Sort by subfolder count, descending - the artist row has 2, the
        // album rows 0.
        app.sort = Some((SortColumn::Subfolders, false));
        let order_before: Vec<String> = app
            .visible_rows()
            .iter()
            .map(|&i| app.files[i].name.clone())
            .collect();
        assert_eq!(
            order_before.first().map(|n| n.starts_with("Artist")),
            Some(true),
            "the artist row sorts first with 2 subfolders: {:?}",
            order_before
        );

        // Expand Album A (asynchronously) and re-render.
        let album_row = app
            .files
            .iter()
            .position(|f| f.is_dir && f.path == album_a)
            .unwrap();
        app.toggle_row_expand(album_row);
        guard = 0;
        while app.expanding.is_some() {
            app.poll_expanding();
            std::thread::sleep(std::time::Duration::from_millis(2));
            guard += 1;
            assert!(guard < 10000, "expansion did not settle");
        }

        let order: Vec<String> = app
            .visible_rows()
            .iter()
            .map(|&i| app.files[i].name.clone())
            .collect();
        // Artist row first (2 subfolders), then Album A and its files
        // right beneath it, then Album B - NOT the two files at the
        // bottom of the list.
        assert_eq!(
            order,
            vec![
                "Artist".to_string(),
                "Album A".to_string(),
                "1 - One.wav".to_string(),
                "2 - Two.wav".to_string(),
                "Album B".to_string(),
            ]
        );
        let _ = std::fs::remove_dir_all(&root);
    }
}
