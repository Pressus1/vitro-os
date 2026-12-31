//! VitroOS 2.2 — Native Rust Frosted-Glass File Manager (`vitro-files`)
//! Combines ideas from COSMIC Files (breadcrumbs, grid/list), Yazi (3-pane instant preview & filter),
//! and Spacedrive (smoked-obsidian glass UI, disk gauge, inspector card) in a single lightweight Rust binary.

use gtk::cairo;
use gtk::gdk;
use gtk::gdk_pixbuf::Pixbuf;
use gtk::prelude::*;
use std::cell::RefCell;
use std::ffi::CString;
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::rc::Rc;

// All launches are asynchronous. Reap children from the existing GTK loop.
fn launch(command: &mut Command) -> std::io::Result<()> {
    let child = command.spawn()?;
    let pid = gtk::glib::Pid(child.id() as i32);
    gtk::glib::source::child_watch_add_local(pid, |_, _| {});
    Ok(())
}

fn open_document(path: &Path) {
    let ext = path.extension().and_then(|v| v.to_str()).unwrap_or_default();
    let mut command = if ext.eq_ignore_ascii_case("deb") || ext.eq_ignore_ascii_case("appimage") {
        let mut store = Command::new("/usr/bin/vitro-store");
        store.arg("open");
        store
    } else {
        Command::new("xdg-open")
    };
    if let Err(e) = launch(command.arg(path)) {
        let _ = launch(Command::new("notify-send").args(["Vitro", &e.to_string()]));
    }
}

const CSS: &str = r#"
window.vitro-files {
    background-color: transparent;
    color: #F4EFE6;
}
.vf-header {
    border-bottom: 1px solid rgba(255, 248, 235, 0.10);
    padding: 10px 14px;
}
.vf-sidebar {
    background-color: rgba(8, 9, 12, 0.45);
    border-right: 1px solid rgba(255, 248, 235, 0.09);
    padding: 14px 12px;
}
.vf-inspector {
    background-color: rgba(8, 9, 12, 0.42);
    border-left: 1px solid rgba(255, 248, 235, 0.09);
    padding: 14px 14px;
}
.vf-statusbar {
    border-top: 1px solid rgba(255, 248, 235, 0.09);
    padding: 6px 14px;
    font-size: 11px;
    color: #A8A29E;
}
.vf-brand {
    font-size: 14.5px;
    font-weight: 700;
    color: #FAF6F0;
}
.vf-rust-badge {
    background-color: rgba(94, 234, 212, 0.14);
    border: 1px solid rgba(94, 234, 212, 0.38);
    border-radius: 99px;
    padding: 2px 8px;
    color: #5EEAD4;
    font-size: 9.5px;
    font-weight: 700;
}
.vf-sec-hdr {
    font-size: 9.5px;
    font-weight: 700;
    letter-spacing: 1.4px;
    color: #E5B87A;
    margin-top: 6px;
}
button.vf-nav-btn {
    background-image: none;
    background-color: rgba(255, 250, 240, 0.06);
    border: 1px solid rgba(255, 248, 235, 0.12);
    border-radius: 10px;
    padding: 5px 10px;
    color: #F4EFE6;
    font-size: 12px;
}
button.vf-nav-btn:hover {
    background-color: rgba(229, 184, 122, 0.20);
    border-color: rgba(229, 184, 122, 0.50);
    color: #FEF3C7;
}
button.vf-win-btn {
    background-image: none;
    background-color: rgba(255, 250, 240, 0.06);
    border: 1px solid rgba(255, 248, 235, 0.10);
    border-radius: 9px;
    min-width: 28px;
    min-height: 26px;
    padding: 0;
    color: #D6D3D1;
    font-size: 12px;
}
button.vf-win-btn:hover {
    background-color: rgba(229, 184, 122, 0.24);
    color: #FEF3C7;
}
button.vf-win-close:hover {
    background-color: rgba(248, 113, 113, 0.35);
    border-color: #F87171;
    color: #FECACA;
}
button.vf-crumb {
    background-image: none;
    background-color: rgba(255, 250, 240, 0.055);
    border: 1px solid rgba(255, 248, 235, 0.10);
    border-radius: 9px;
    padding: 4px 10px;
    color: #D6D3D1;
    font-size: 11.5px;
}
button.vf-crumb:hover {
    background-color: rgba(229, 184, 122, 0.18);
    color: #FAF6F0;
}
button.vf-crumb-active {
    background-image: none;
    background-color: rgba(229, 184, 122, 0.22);
    border: 1px solid rgba(229, 184, 122, 0.52);
    border-radius: 9px;
    padding: 4px 10px;
    color: #FEF3C7;
    font-size: 11.5px;
    font-weight: 700;
}
button.vf-place {
    background-image: none;
    background-color: transparent;
    border: 1px solid transparent;
    border-radius: 11px;
    padding: 8px 10px;
    color: #D6D3D1;
    font-size: 12px;
}
button.vf-place:hover {
    background-color: rgba(255, 250, 240, 0.07);
    color: #FAF6F0;
}
button.vf-place-active {
    background-image: none;
    background-color: rgba(229, 184, 122, 0.20);
    border: 1px solid rgba(229, 184, 122, 0.48);
    border-radius: 11px;
    padding: 8px 10px;
    color: #FEF3C7;
    font-size: 12px;
    font-weight: 700;
}
button.vf-item-card {
    background-image: none;
    background-color: rgba(255, 250, 240, 0.045);
    border: 1px solid rgba(255, 248, 235, 0.08);
    border-radius: 14px;
    padding: 10px 8px;
    color: #F4EFE6;
}
button.vf-item-card:hover {
    background-color: rgba(229, 184, 122, 0.15);
    border-color: rgba(229, 184, 122, 0.42);
}
button.vf-item-selected {
    background-image: none;
    background-color: rgba(229, 184, 122, 0.24);
    border: 1.5px solid rgba(229, 184, 122, 0.78);
    border-radius: 14px;
    padding: 10px 8px;
    color: #FEF3C7;
}
button.vf-list-row {
    background-image: none;
    background-color: rgba(255, 250, 240, 0.035);
    border: 1px solid rgba(255, 248, 235, 0.07);
    border-radius: 11px;
    padding: 7px 12px;
    color: #F4EFE6;
}
button.vf-list-row:hover {
    background-color: rgba(229, 184, 122, 0.14);
    border-color: rgba(229, 184, 122, 0.38);
}
button.vf-list-selected {
    background-image: none;
    background-color: rgba(229, 184, 122, 0.24);
    border: 1.5px solid rgba(229, 184, 122, 0.78);
    border-radius: 11px;
    padding: 7px 12px;
    color: #FEF3C7;
}
entry.vf-search {
    background-image: none;
    background-color: rgba(255, 250, 240, 0.065);
    border: 1px solid rgba(255, 248, 235, 0.15);
    border-radius: 10px;
    padding: 5px 11px;
    color: #FAF6F0;
    font-size: 12px;
    caret-color: #E5B87A;
}
entry.vf-search:focus {
    border-color: rgba(229, 184, 122, 0.65);
}
.vf-card {
    background-color: rgba(255, 250, 240, 0.045);
    border: 1px solid rgba(255, 248, 235, 0.10);
    border-radius: 14px;
    padding: 10px;
}
.vf-code-preview {
    background-color: rgba(6, 7, 10, 0.78);
    border: 1px solid rgba(255, 248, 235, 0.10);
    border-radius: 11px;
    padding: 8px 10px;
    font-family: "JetBrains Mono", monospace;
    font-size: 9.5px;
    color: #99F6E4;
}
.vf-dim {
    font-size: 10.5px;
    color: #A8A29E;
}
.vf-item-name {
    font-size: 11.5px;
    font-weight: 600;
    color: #FAF6F0;
}
.vf-insp-title {
    font-size: 13.5px;
    font-weight: 700;
    color: #FAF6F0;
}
button.vf-act-primary {
    background-image: none;
    background-color: rgba(229, 184, 122, 0.24);
    border: 1px solid #E5B87A;
    border-radius: 10px;
    padding: 7px 10px;
    color: #FEF3C7;
    font-size: 11.5px;
    font-weight: 700;
}
button.vf-act-primary:hover {
    background-color: rgba(229, 184, 122, 0.36);
}
button.vf-act-danger {
    background-image: none;
    background-color: rgba(248, 113, 113, 0.14);
    border: 1px solid rgba(248, 113, 113, 0.38);
    border-radius: 10px;
    padding: 7px 10px;
    color: #FECACA;
    font-size: 11.5px;
}
button.vf-act-danger:hover {
    background-color: rgba(248, 113, 113, 0.30);
}
progressbar trough {
    min-height: 7px;
    border-radius: 99px;
    background-color: rgba(255, 250, 240, 0.08);
}
progressbar progress {
    min-height: 7px;
    border-radius: 99px;
    background-color: #5EEAD4;
}
scrolledwindow, viewport {
    background-color: transparent;
}
"#;

#[derive(Clone)]
struct FileEntry {
    name: String,
    path: PathBuf,
    is_dir: bool,
    size: u64,
    mode: u32,
}

struct AppState {
    current_dir: PathBuf,
    history: Vec<PathBuf>,
    history_idx: usize,
    show_hidden: bool,
    grid_mode: bool,
    filter: String,
    catalog: Vec<Listing>,
    page: usize,
    last_click: Option<(PathBuf, u32)>,
    selected_path: Option<PathBuf>,
}

fn draw_glass(cr: &cairo::Context, width: f64, height: f64) {
    cr.set_operator(cairo::Operator::Source);
    cr.set_source_rgba(0.0, 0.0, 0.0, 0.0);
    let _ = cr.paint();
    cr.set_operator(cairo::Operator::Over);

    let (x, y, w, h, r) = (1.5, 1.5, (width - 3.0).max(4.0), (height - 3.0).max(4.0), 18.0);
    let pi = std::f64::consts::PI;

    let trace = || {
        cr.new_sub_path();
        cr.arc(x + w - r, y + r, r, -pi / 2.0, 0.0);
        cr.arc(x + w - r, y + h - r, r, 0.0, pi / 2.0);
        cr.arc(x + r, y + h - r, r, pi / 2.0, pi);
        cr.arc(x + r, y + r, r, pi, 1.5 * pi);
        cr.close_path();
    };

    let grad = cairo::LinearGradient::new(0.0, 0.0, 0.0, height);
    grad.add_color_stop_rgba(0.0, 0.082, 0.088, 0.108, 0.84);
    grad.add_color_stop_rgba(0.5, 0.055, 0.058, 0.072, 0.80);
    grad.add_color_stop_rgba(1.0, 0.042, 0.045, 0.058, 0.84);
    trace();
    let _ = cr.set_source(&grad);
    let _ = cr.fill();

    let sheen = cairo::LinearGradient::new(0.0, 0.0, width * 0.5, height * 0.35);
    sheen.add_color_stop_rgba(0.0, 1.0, 0.96, 0.88, 0.055);
    sheen.add_color_stop_rgba(1.0, 1.0, 0.96, 0.88, 0.0);
    trace();
    let _ = cr.set_source(&sheen);
    let _ = cr.fill();

    let rim = cairo::LinearGradient::new(0.0, 0.0, 0.0, height);
    rim.add_color_stop_rgba(0.0, 1.0, 0.96, 0.88, 0.30);
    rim.add_color_stop_rgba(0.35, 0.90, 0.72, 0.48, 0.16);
    rim.add_color_stop_rgba(1.0, 0.85, 0.88, 0.95, 0.11);
    trace();
    let _ = cr.set_source(&rim);
    cr.set_line_width(1.25);
    let _ = cr.stroke();
}

fn format_size(bytes: u64) -> String {
    const KB: f64 = 1024.0;
    const MB: f64 = KB * 1024.0;
    const GB: f64 = MB * 1024.0;
    let b = bytes as f64;
    if b >= GB {
        format!("{:.1} ГБ", b / GB)
    } else if b >= MB {
        format!("{:.1} МБ", b / MB)
    } else if b >= KB {
        format!("{:.0} КБ", b / KB)
    } else {
        format!("{} Б", bytes)
    }
}

fn format_mode(mode: u32) -> String {
    let mut s = String::with_capacity(9);
    let bits = [
        (0o400, 'r'), (0o200, 'w'), (0o100, 'x'),
        (0o040, 'r'), (0o020, 'w'), (0o010, 'x'),
        (0o004, 'r'), (0o002, 'w'), (0o001, 'x'),
    ];
    for (mask, ch) in bits {
        s.push(if (mode & mask) != 0 { ch } else { '-' });
    }
    s
}

fn disk_usage_for(path: &Path) -> Option<(u64, u64)> {
    let cstr = CString::new(path.to_string_lossy().as_bytes()).ok()?;
    let mut stat: libc::statvfs = unsafe { std::mem::zeroed() };
    let rc = unsafe { libc::statvfs(cstr.as_ptr(), &mut stat) };
    if rc == 0 && stat.f_blocks > 0 {
        let total = (stat.f_blocks as u64) * (stat.f_frsize as u64);
        let avail = (stat.f_bavail as u64) * (stat.f_frsize as u64);
        let used = total.saturating_sub(avail);
        Some((used, total))
    } else {
        None
    }
}

fn is_image(path: &Path) -> bool {
    matches!(
        path.extension().and_then(|e| e.to_str()).map(|s| s.to_lowercase()).as_deref(),
        Some("jpg" | "jpeg" | "png" | "webp" | "gif" | "bmp" | "svg")
    )
}

fn is_text_like(path: &Path) -> bool {
    matches!(
        path.extension().and_then(|e| e.to_str()).map(|s| s.to_lowercase()).as_deref(),
        Some("txt" | "md" | "rs" | "py" | "sh" | "json" | "toml" | "conf" | "ini" | "xml" | "css" | "js" | "yml" | "yaml" | "desktop" | "log" | "rasi")
    )
}

#[derive(Clone, Copy)]
enum IconKind {
    Folder,
    FolderDocs,
    FolderDownloads,
    FolderPictures,
    Image,
    Code,
    Archive,
    Media,
    Text,
}

fn icon_kind_for(entry: &FileEntry) -> IconKind {
    if entry.is_dir {
        let low = entry.name.to_lowercase();
        if low.contains("загруз") || low == "downloads" {
            return IconKind::FolderDownloads;
        }
        if low.contains("изображ") || low == "pictures" || low == "backgrounds" {
            return IconKind::FolderPictures;
        }
        if low.contains("докум") || low == "documents" {
            return IconKind::FolderDocs;
        }
        return IconKind::Folder;
    }
    match entry.path.extension().and_then(|e| e.to_str()).map(|s| s.to_lowercase()).as_deref() {
        Some("jpg" | "jpeg" | "png" | "webp" | "gif" | "svg") => IconKind::Image,
        Some("rs" | "py" | "sh" | "js" | "c" | "cpp" | "toml" | "json" | "xml" | "css") => IconKind::Code,
        Some("zip" | "tar" | "gz" | "xz" | "zst" | "7z" | "rar" | "iso") => IconKind::Archive,
        Some("mp3" | "wav" | "ogg" | "flac" | "mp4" | "mkv" | "webm") => IconKind::Media,
        _ => IconKind::Text,
    }
}

fn draw_rrect(cr: &cairo::Context, x: f64, y: f64, w: f64, h: f64, r: f64) {
    let pi = std::f64::consts::PI;
    let r = r.min(w / 2.0).min(h / 2.0);
    cr.new_sub_path();
    cr.arc(x + w - r, y + r, r, -pi / 2.0, 0.0);
    cr.arc(x + w - r, y + h - r, r, 0.0, pi / 2.0);
    cr.arc(x + r, y + h - r, r, pi / 2.0, pi);
    cr.arc(x + r, y + r, r, pi, 1.5 * pi);
    cr.close_path();
}

/// Custom sculptural frosted-glass vector icons in Vitro's Obsidian + Champagne-Amber + Jade-Mint palette (zero blue!).
fn load_glass_icon(kind: IconKind, size: i32) -> gtk::Widget {
    let area = gtk::DrawingArea::new();
    area.set_size_request(size, size);
    area.connect_draw(move |_, cr| {
        let s = size as f64;
        let sc = s / 48.0;
        cr.scale(sc, sc);

        match kind {
            IconKind::Folder | IconKind::FolderDocs | IconKind::FolderDownloads | IconKind::FolderPictures => {
                // Back smoked-champagne tab layer
                let back = cairo::LinearGradient::new(0.0, 8.0, 0.0, 38.0);
                back.add_color_stop_rgba(0.0, 0.90, 0.72, 0.48, 0.42);
                back.add_color_stop_rgba(1.0, 0.55, 0.42, 0.28, 0.30);
                draw_rrect(cr, 4.0, 9.0, 18.0, 10.0, 3.5);
                let _ = cr.set_source(&back);
                let _ = cr.fill();
                draw_rrect(cr, 4.0, 13.0, 40.0, 27.0, 5.5);
                let _ = cr.set_source(&back);
                let _ = cr.fill();

                // Front frosted glass leaf with warm champagne-pearl sheen
                let front = cairo::LinearGradient::new(4.0, 15.0, 44.0, 42.0);
                front.add_color_stop_rgba(0.0, 0.94, 0.80, 0.58, 0.52);
                front.add_color_stop_rgba(0.45, 0.82, 0.65, 0.42, 0.34);
                front.add_color_stop_rgba(1.0, 0.20, 0.19, 0.22, 0.72);
                draw_rrect(cr, 4.0, 16.0, 40.0, 25.0, 6.0);
                let _ = cr.set_source(&front);
                let _ = cr.fill();

                // Specular pearl glass rim highlight
                let rim = cairo::LinearGradient::new(0.0, 16.0, 0.0, 41.0);
                rim.add_color_stop_rgba(0.0, 1.0, 0.96, 0.88, 0.72);
                rim.add_color_stop_rgba(0.5, 0.92, 0.76, 0.52, 0.38);
                rim.add_color_stop_rgba(1.0, 1.0, 0.96, 0.88, 0.16);
                draw_rrect(cr, 4.5, 16.5, 39.0, 24.0, 5.5);
                let _ = cr.set_source(&rim);
                cr.set_line_width(1.2);
                let _ = cr.stroke();

                // Subtle etched inner emblem
                cr.set_source_rgba(1.0, 0.97, 0.90, 0.85);
                cr.set_line_width(1.7);
                cr.set_line_cap(cairo::LineCap::Round);
                cr.set_line_join(cairo::LineJoin::Round);
                match kind {
                    IconKind::FolderDownloads => {
                        cr.move_to(24.0, 23.0); cr.line_to(24.0, 33.0);
                        cr.move_to(19.5, 29.0); cr.line_to(24.0, 33.5); cr.line_to(28.5, 29.0);
                        let _ = cr.stroke();
                    }
                    IconKind::FolderDocs => {
                        cr.move_to(18.0, 25.5); cr.line_to(30.0, 25.5);
                        cr.move_to(18.0, 29.5); cr.line_to(30.0, 29.5);
                        cr.move_to(18.0, 33.5); cr.line_to(25.5, 33.5);
                        let _ = cr.stroke();
                    }
                    IconKind::FolderPictures => {
                        cr.move_to(17.5, 33.5); cr.line_to(22.0, 27.5); cr.line_to(25.5, 31.0); cr.line_to(28.0, 28.5); cr.line_to(31.0, 33.5);
                        let _ = cr.stroke();
                        cr.arc(28.5, 24.5, 1.6, 0.0, std::f64::consts::TAU);
                        let _ = cr.fill();
                    }
                    _ => {
                        // Minimal horizontal glass groove
                        cr.set_source_rgba(1.0, 0.96, 0.88, 0.35);
                        cr.move_to(13.0, 21.0); cr.line_to(35.0, 21.0);
                        let _ = cr.stroke();
                    }
                }
            }
            _ => {
                // Frosted glass document / file card
                let (accent_r, accent_g, accent_b) = match kind {
                    IconKind::Image => (0.37, 0.92, 0.83),   // jade-mint
                    IconKind::Code => (0.90, 0.72, 0.48),    // champagne-amber
                    IconKind::Archive => (0.88, 0.68, 0.44), // warm gold
                    IconKind::Media => (0.85, 0.76, 0.96),   // pale opal-violet
                    _ => (0.92, 0.90, 0.86),                 // warm pearl
                };
                let body = cairo::LinearGradient::new(8.0, 5.0, 40.0, 43.0);
                body.add_color_stop_rgba(0.0, accent_r, accent_g, accent_b, 0.28);
                body.add_color_stop_rgba(0.55, 0.14, 0.15, 0.19, 0.72);
                body.add_color_stop_rgba(1.0, 0.08, 0.09, 0.12, 0.85);
                draw_rrect(cr, 9.0, 5.0, 30.0, 38.0, 6.0);
                let _ = cr.set_source(&body);
                let _ = cr.fill();

                let rim = cairo::LinearGradient::new(0.0, 5.0, 0.0, 43.0);
                rim.add_color_stop_rgba(0.0, accent_r, accent_g, accent_b, 0.75);
                rim.add_color_stop_rgba(1.0, 1.0, 0.96, 0.88, 0.18);
                draw_rrect(cr, 9.5, 5.5, 29.0, 37.0, 5.5);
                let _ = cr.set_source(&rim);
                cr.set_line_width(1.2);
                let _ = cr.stroke();

                // Crisp inner vector glyph
                cr.set_source_rgba(accent_r, accent_g, accent_b, 0.92);
                cr.set_line_width(1.8);
                cr.set_line_cap(cairo::LineCap::Round);
                cr.set_line_join(cairo::LineJoin::Round);
                match kind {
                    IconKind::Image => {
                        cr.move_to(15.0, 32.0); cr.line_to(21.5, 23.0); cr.line_to(26.5, 28.5); cr.line_to(29.5, 25.0); cr.line_to(33.5, 32.0);
                        let _ = cr.stroke();
                        cr.arc(29.0, 17.5, 2.5, 0.0, std::f64::consts::TAU);
                        let _ = cr.fill();
                    }
                    IconKind::Code => {
                        cr.move_to(19.0, 20.0); cr.line_to(14.5, 24.5); cr.line_to(19.0, 29.0);
                        cr.move_to(29.0, 20.0); cr.line_to(33.5, 24.5); cr.line_to(29.0, 29.0);
                        cr.move_to(25.5, 18.0); cr.line_to(22.5, 31.0);
                        let _ = cr.stroke();
                    }
                    IconKind::Archive => {
                        draw_rrect(cr, 16.0, 17.0, 16.0, 15.0, 3.0);
                        let _ = cr.stroke();
                        cr.move_to(24.0, 17.0); cr.line_to(24.0, 32.0);
                        let _ = cr.stroke();
                    }
                    _ => {
                        cr.move_to(15.5, 18.0); cr.line_to(32.5, 18.0);
                        cr.move_to(15.5, 24.0); cr.line_to(32.5, 24.0);
                        cr.move_to(15.5, 30.0); cr.line_to(26.0, 30.0);
                        let _ = cr.stroke();
                    }
                }
            }
        }
        gtk::glib::Propagation::Proceed
    });
    area.upcast()
}

const PAGE: usize = 48;
struct Listing {
    path: PathBuf,
    key: String,
    is_dir: bool,
}

fn read_entries(dir: &Path, show_hidden: bool) -> std::io::Result<Vec<Listing>> {
    let mut list = Vec::new();
    for item in fs::read_dir(dir)? {
        let item = item?;
        let key = item.file_name().to_string_lossy().to_lowercase();
        if !show_hidden && key.starts_with('.') { continue; }
        let path = item.path();
        let is_dir = match item.file_type() {
            Ok(t) if !t.is_symlink() => t.is_dir(),
            _ => path.is_dir(),
        };
        list.push(Listing { key, path, is_dir });
    }
    list.sort_unstable_by(|a,b| b.is_dir.cmp(&a.is_dir)
        .then_with(|| a.key.cmp(&b.key)).then_with(|| a.path.cmp(&b.path)));
    Ok(list)
}

fn advice(error: &std::io::Error) -> String {
    use std::io::ErrorKind::*;
    let text = match error.kind() {
        AlreadyExists => "Это имя уже занято. Выберите другое имя.",
        PermissionDenied => "Доступ запрещён. Проверьте права или выберите домашнюю папку.",
        NotFound => "Объект больше не доступен. Обновите список клавишей F5.",
        _ if error.raw_os_error() == Some(libc::ENOSPC) => "Свободное место закончилось. Освободите место и повторите.",
        _ => "Операция не выполнена. Проверьте диск и права доступа.",
    };
    format!("{}\n{}",text,error)
}

struct UiRefs {
    window: gtk::Window,
    crumbs_box: gtk::Box,
    content_box: gtk::Box,
    inspector_box: gtk::Box,
    status_left: gtk::Label,
    status_right: gtk::Label,
    places_btns: Vec<(PathBuf, gtk::Button)>,
    disk_bar: gtk::ProgressBar,
    disk_lbl: gtk::Label,
    highlight: RefCell<Option<gtk::Button>>,
}

fn rebuild_ui(state: &Rc<RefCell<AppState>>, ui: &Rc<UiRefs>) {
    let scanned = {
        let st=state.borrow();
        read_entries(&st.current_dir, st.show_hidden)
    };
    match scanned {
        Ok(items) => state.borrow_mut().catalog = items,
        Err(e) => {
            state.borrow_mut().catalog.clear();
            render_page(state,ui);
            ui.status_left.set_text("Не удалось прочитать папку. F5 — повторить");
            return report_error(ui,&advice(&e));
        }
    }
    render_page(state,ui);
}

fn bind_entry(btn:&gtk::Button, item:&FileEntry, state:&Rc<RefCell<AppState>>, ui:&Rc<UiRefs>,grid:bool) {
    let (plain,selected) = if grid { ("vf-item-card","vf-item-selected") } else { ("vf-list-row","vf-list-selected") };
    if state.borrow().selected_path.as_ref()==Some(&item.path) {
        *ui.highlight.borrow_mut()=Some(btn.clone());
    }
    let st=state.clone();
    let ui=ui.clone();
    let entry=item.clone();
    btn.connect_button_press_event(move |button,ev| {
        use gtk::glib::Propagation::{Proceed,Stop};
        if ev.button()!=1 || ev.event_type()!=gdk::EventType::ButtonPress { return Proceed; }
        let previous=st.borrow_mut().last_click.take();
        if matches!(previous, Some((path,time)) if path==entry.path && ev.time().wrapping_sub(time)<=400) {
            if entry.is_dir { navigate_to(&st,&ui,entry.path.clone()); }
            else { open_document(&entry.path); }
            return Stop;
        }
        let mut data=st.borrow_mut();
        data.last_click=Some((entry.path.clone(),ev.time()));
        if data.selected_path.as_ref()==Some(&entry.path) { return Proceed; }
        data.selected_path=Some(entry.path.clone());
        drop(data);
        if let Some(old)=ui.highlight.replace(Some(button.clone())) {
            old.style_context().remove_class(selected);
            old.style_context().add_class(plain);
        }
        button.style_context().remove_class(plain);
        button.style_context().add_class(selected);
        rebuild_inspector(&st,&ui,Some(&entry));
        Proceed
    });
}

// One scan on navigation or F5. Filter and page changes reuse the sorted catalog.
fn render_page(state: &Rc<RefCell<AppState>>, ui: &Rc<UiRefs>) {
    ui.highlight.borrow_mut().take();
    let (cur_dir, entries, selected_path, grid_mode, page, total) = {
        let mut st=state.borrow_mut();
        st.last_click=None;
        let key=st.filter.trim().to_lowercase();
        let matched:Vec<_>=st.catalog.iter().filter(|e|e.key.contains(&key)).collect();
        let total=matched.len();
        let page=st.selected_path.as_ref().and_then(|p|matched.iter().position(|e|&e.path==p))
            .map(|n|n/PAGE).unwrap_or(st.page).min(total.saturating_sub(1)/PAGE);
        let entries:Vec<_>=matched.into_iter().skip(page*PAGE).take(PAGE).map(|e|{
            let meta=fs::metadata(&e.path).ok();
            FileEntry {
                name:e.path.file_name().unwrap_or_default().to_string_lossy().into_owned(),
                path:e.path.clone(),is_dir:e.is_dir,
                size:meta.as_ref().map(|m|m.len()).unwrap_or(0),
                mode:meta.map(|m|m.permissions().mode()).unwrap_or(0),
            }
        }).collect();
        st.page=page;
        if !entries.iter().any(|e|Some(&e.path)==st.selected_path.as_ref()) {
            st.selected_path=entries.first().map(|e|e.path.clone());
        }
        (st.current_dir.clone(),entries,st.selected_path.clone(),st.grid_mode,page,total)
    };

    // Update sidebar active state
    for (p, btn) in &ui.places_btns {
        let ctx = btn.style_context();
        ctx.remove_class("vf-place");
        ctx.remove_class("vf-place-active");
        if *p == cur_dir {
            ctx.add_class("vf-place-active");
        } else {
            ctx.add_class("vf-place");
        }
    }

    // Update disk bar
    if let Some((used, total)) = disk_usage_for(&cur_dir) {
        let frac = if total > 0 { (used as f64 / total as f64).clamp(0.02, 1.0) } else { 0.0 };
        ui.disk_bar.set_fraction(frac);
        ui.disk_lbl.set_text(&format!("{} / {}", format_size(used), format_size(total)));
    }

    // Rebuild clickable Breadcrumb pills (COSMIC Files style)
    for child in ui.crumbs_box.children() {
        ui.crumbs_box.remove(&child);
    }
    let mut accum = PathBuf::new();
    let comps: Vec<_> = cur_dir.components().collect();
    for (idx, comp) in comps.iter().enumerate() {
        accum.push(comp.as_os_str());
        if comps.len() > 4 && idx > 0 && idx + 2 < comps.len() { continue; }
        let target = accum.clone();
        let label = match comp {
            std::path::Component::RootDir => "/".to_string(),
            _ => comp.as_os_str().to_string_lossy().to_string(),
        };
        if idx > 0 {
            let sep = gtk::Label::new(Some("›"));
            sep.style_context().add_class("vf-dim");
            ui.crumbs_box.pack_start(&sep, false, false, 1);
        }
        let btn = gtk::Button::with_label(&label);
        btn.set_tooltip_text(Some(&target.to_string_lossy()));
        if let Some(text) = btn.child().and_then(|c| c.downcast::<gtk::Label>().ok()) {
            text.set_ellipsize(gtk::pango::EllipsizeMode::Middle);
            text.set_max_width_chars(12);
        }
        btn.style_context().add_class(if idx + 1 == comps.len() { "vf-crumb-active" } else { "vf-crumb" });
        let st_c = Rc::clone(state);
        let ui_c = Rc::clone(ui);
        btn.connect_clicked(move |_| navigate_to(&st_c, &ui_c, target.clone()));
        ui.crumbs_box.pack_start(&btn, false, false, 0);
    }
    ui.crumbs_box.show_all();

    // Rebuild center directory view (Grid or List)
    for child in ui.content_box.children() {
        ui.content_box.remove(&child);
    }

    if total > PAGE {
        let bar=gtk::Box::new(gtk::Orientation::Horizontal,8);
        let pages=(total-1)/PAGE+1;
        for (text,target) in [("‹ Назад",page.saturating_sub(1)),("Далее ›",(page+1).min(pages-1))] {
            let b=gtk::Button::with_label(text);
            b.set_sensitive(target!=page);
            let st=state.clone();
            let view=ui.clone();
            b.connect_clicked(move |_|{
                st.borrow_mut().selected_path=None;
                st.borrow_mut().page=target;
                render_page(&st,&view);
            });
            bar.pack_start(&b,false,false,0);
        }
        let label=gtk::Label::new(Some(&format!("Страница {} из {} · Ctrl+F — поиск",page+1,pages)));
        bar.pack_start(&label,false,false,0);
        ui.content_box.pack_start(&bar,false,false,0);
    }
    if entries.is_empty() {
        let empty = gtk::Label::new(Some("Нет объектов. Esc — сбросить поиск, Ctrl+H — показать скрытые."));
        empty.style_context().add_class("vf-dim");
        empty.set_margin_top(60);
        ui.content_box.pack_start(&empty, true, true, 0);
    } else if grid_mode {
        let grid = gtk::Grid::new();
        grid.set_column_spacing(10);
        grid.set_row_spacing(10);
        grid.set_column_homogeneous(true);
        for (idx, entry) in entries.iter().enumerate() {
            let is_sel = selected_path.as_ref() == Some(&entry.path);
            let btn = gtk::Button::new();
            btn.style_context().add_class(if is_sel { "vf-item-selected" } else { "vf-item-card" });

            let vb = gtk::Box::new(gtk::Orientation::Vertical, 6);
            vb.set_halign(gtk::Align::Center);
            vb.pack_start(&load_glass_icon(icon_kind_for(entry), 44), false, false, 0);

            let lbl = gtk::Label::new(Some(&entry.name));
            lbl.set_ellipsize(gtk::pango::EllipsizeMode::End);
            lbl.set_max_width_chars(15);
            lbl.style_context().add_class("vf-item-name");
            vb.pack_start(&lbl, false, false, 0);

            let meta_str = if entry.is_dir { "Папка".to_string() } else { format_size(entry.size) };
            let ml = gtk::Label::new(Some(&meta_str));
            ml.style_context().add_class("vf-dim");
            vb.pack_start(&ml, false, false, 0);

            btn.add(&vb);

            bind_entry(&btn,entry,state,ui,true);

            grid.attach(&btn, (idx % 4) as i32, (idx / 4) as i32, 1, 1);
        }
        ui.content_box.pack_start(&grid, false, false, 0);
    } else {
        let lb = gtk::Box::new(gtk::Orientation::Vertical, 6);
        for entry in &entries {
            let is_sel = selected_path.as_ref() == Some(&entry.path);
            let btn = gtk::Button::new();
            btn.style_context().add_class(if is_sel { "vf-list-selected" } else { "vf-list-row" });

            let row = gtk::Box::new(gtk::Orientation::Horizontal, 10);
            row.pack_start(&load_glass_icon(icon_kind_for(entry), 24), false, false, 0);

            let nm = gtk::Label::new(Some(&entry.name));
            nm.set_xalign(0.0);
            nm.set_ellipsize(gtk::pango::EllipsizeMode::End);
            nm.style_context().add_class("vf-item-name");
            row.pack_start(&nm, true, true, 0);

            let perm = gtk::Label::new(Some(&format_mode(entry.mode)));
            perm.style_context().add_class("vf-dim");
            row.pack_end(&perm, false, false, 8);

            let sz = gtk::Label::new(Some(&if entry.is_dir { "Папка".to_string() } else { format_size(entry.size) }));
            sz.style_context().add_class("vf-dim");
            row.pack_end(&sz, false, false, 6);

            btn.add(&row);

            bind_entry(&btn,entry,state,ui,false);

            lb.pack_start(&btn, false, false, 0);
        }
        ui.content_box.pack_start(&lb, false, false, 0);
    }
    ui.content_box.show_all();

    // Rebuild Right Inspector Panel (Yazi + Spacedrive live preview)
    rebuild_inspector(state, ui, selected_path.as_ref().and_then(|sp| entries.iter().find(|e| &e.path == sp)));

    // Statusbar
    ui.status_left.set_text(&format!("Объектов: {}  ·  F5 — обновить",total));
    ui.status_right.set_text(&cur_dir.to_string_lossy());
}

fn rebuild_inspector(state: &Rc<RefCell<AppState>>, ui: &Rc<UiRefs>, sel: Option<&FileEntry>) {
    for child in ui.inspector_box.children() {
        ui.inspector_box.remove(&child);
    }

    let hdr = gtk::Label::new(Some("СВЕДЕНИЯ"));
    hdr.set_xalign(0.0);
    hdr.style_context().add_class("vf-sec-hdr");
    ui.inspector_box.pack_start(&hdr, false, false, 0);

    let Some(entry) = sel else {
        let none = gtk::Label::new(Some("Выберите файл или папку для мгновенного предпросмотра"));
        none.set_line_wrap(true);
        none.set_xalign(0.0);
        none.style_context().add_class("vf-dim");
        ui.inspector_box.pack_start(&none, false, false, 8);
        ui.inspector_box.show_all();
        return;
    };

    // Live Visual / Code / Icon Preview Card
    let preview_card = gtk::Box::new(gtk::Orientation::Vertical, 8);
    preview_card.style_context().add_class("vf-card");

    if entry.mode & libc::S_IFMT == libc::S_IFREG && entry.size < 8*1024*1024 && is_image(&entry.path) {
        if let Ok(pb) = Pixbuf::from_file_at_scale(&entry.path, 224, 146, true) {
            let img = gtk::Image::from_pixbuf(Some(&pb));
            preview_card.pack_start(&img, false, false, 2);
        } else {
            preview_card.pack_start(&load_glass_icon(icon_kind_for(entry), 60), false, false, 6);
        }
    } else if entry.mode & libc::S_IFMT == libc::S_IFREG && is_text_like(&entry.path) && entry.size < 256_000 {
        if let Ok(txt) = fs::read_to_string(&entry.path) {
            let snippet: String = txt.lines().take(12).collect::<Vec<_>>().join("\n");
            let code = gtk::Label::new(Some(if snippet.is_empty() { "(пустой файл)" } else { &snippet }));
            code.set_xalign(0.0);
            code.set_line_wrap(true);
            code.set_max_width_chars(30);
            code.style_context().add_class("vf-code-preview");
            preview_card.pack_start(&code, false, false, 2);
        }
    } else {
        preview_card.pack_start(&load_glass_icon(icon_kind_for(entry), 60), false, false, 8);
    }

    let name_lbl = gtk::Label::new(Some(&entry.name));
    name_lbl.set_xalign(0.0);
    name_lbl.set_ellipsize(gtk::pango::EllipsizeMode::Middle);
    name_lbl.set_max_width_chars(24);
    name_lbl.style_context().add_class("vf-insp-title");
    preview_card.pack_start(&name_lbl, false, false, 0);

    let detail = if entry.is_dir {
        let count = match fs::read_dir(&entry.path).map(|d| d.take(1001).count()) { Ok(1001) => "1000+".to_string(), Ok(n)=>n.to_string(), Err(_)=>"нет доступа".to_string() };
        format!("Папка  ·  {} объектов\nПрава: {}", count, format_mode(entry.mode))
    } else {
        format!("Размер: {}\nПрава: {}", format_size(entry.size), format_mode(entry.mode))
    };
    let dl = gtk::Label::new(Some(&detail));
    dl.set_xalign(0.0);
    dl.style_context().add_class("vf-dim");
    preview_card.pack_start(&dl, false, false, 0);
    ui.inspector_box.pack_start(&preview_card, false, false, 4);

    // Quick Action Buttons
    let act_box = gtk::Box::new(gtk::Orientation::Vertical, 7);

    let b_open = gtk::Button::with_label(if entry.is_dir { "Открыть папку" } else { "Открыть файл" });
    b_open.style_context().add_class("vf-act-primary");
    {
        let st_c = Rc::clone(state);
        let ui_c = Rc::clone(ui);
        let p = entry.path.clone();
        let is_d = entry.is_dir;
        b_open.connect_clicked(move |_| {
            if is_d {
                navigate_to(&st_c, &ui_c, p.clone());
            } else {
                open_document(&p);
            }
        });
    }
    act_box.pack_start(&b_open, false, false, 0);

    let b_copy = gtk::Button::with_label("Копировать путь");
    b_copy.style_context().add_class("vf-nav-btn");
    {
        let p_str = entry.path.to_string_lossy().to_string();
        b_copy.connect_clicked(move |_| {
            let clip = gtk::Clipboard::get(&gdk::SELECTION_CLIPBOARD);
            clip.set_text(&p_str);
            let _ = launch(Command::new("notify-send").args(["Файлы Vitro", &format!("Путь скопирован: {}", p_str)]));
        });
    }
    act_box.pack_start(&b_copy, false, false, 0);

    let b_term = gtk::Button::with_label("Терминал здесь");
    b_term.style_context().add_class("vf-nav-btn");
    {
        let dir = if entry.is_dir { entry.path.clone() } else { entry.path.parent().unwrap_or(Path::new("/")).to_path_buf() };
        b_term.connect_clicked(move |_| {
            let _ = launch(Command::new("xfce4-terminal").arg("--working-directory").arg(&dir));
        });
    }
    act_box.pack_start(&b_term, false, false, 0);

    for (label, rename) in [("Переименовать   F2", true), ("В корзину", false)] {
        let button = gtk::Button::with_label(label);
        button.style_context().add_class(if rename { "vf-nav-btn" } else { "vf-act-danger" });
        let (st, view) = (Rc::clone(state), Rc::clone(ui));
        let path = entry.path.clone();
        button.connect_clicked(move |_| {
            if rename { rename_file(&st, &view, &path); }
            else { trash_file(&st, &view, &path); }
        });
        act_box.pack_start(&button, false, false, 0);
    }

    ui.inspector_box.pack_start(&act_box, false, false, 6);
    ui.inspector_box.show_all();
}

fn report_error(ui: &UiRefs, msg: &str) {
    let dlg = gtk::MessageDialog::new(Some(&ui.window), gtk::DialogFlags::MODAL,
        gtk::MessageType::Error, gtk::ButtonsType::Close, msg);
    dlg.run();
    dlg.hide();
    dlg.close();
}

fn text_input(ui: &UiRefs, title: &str, initial: &str) -> Option<String> {
    let dlg = gtk::Dialog::with_buttons(Some(title), Some(&ui.window), gtk::DialogFlags::MODAL,
        &[("Отмена", gtk::ResponseType::Cancel), ("ОК", gtk::ResponseType::Ok)]);
    let field = gtk::Entry::new();
    field.set_width_chars(40);
    field.set_text(initial);
    field.select_region(0, -1);
    dlg.set_default_response(gtk::ResponseType::Ok);
    field.set_activates_default(true);
    dlg.content_area().pack_start(&field, true, true, 12);
    dlg.show_all();
    let result = (dlg.run() == gtk::ResponseType::Ok).then(|| field.text().to_string());
    dlg.hide();
    dlg.close();
    result
}

fn valid_name(name: &str) -> bool {
    !name.trim().is_empty() && name != "." && name != ".." && !name.contains('/')
}

fn rename_file(st: &Rc<RefCell<AppState>>, ui: &Rc<UiRefs>, path: &Path) {
    let name = path.file_name().unwrap_or_default().to_string_lossy();
    if let Some(new) = text_input(ui, "Переименовать", &name) {
        if new == name { return; }
        if !valid_name(&new) { return report_error(ui, "Введите имя без разделителей пути."); }
        let target = path.with_file_name(new);
        // RENAME_NOREPLACE prevents overwriting even when the target appears during the dialog.
        let src = CString::new(path.as_os_str().as_encoded_bytes()).unwrap();
        let dst = CString::new(target.as_os_str().as_encoded_bytes()).unwrap();
        let result = unsafe { libc::renameat2(libc::AT_FDCWD, src.as_ptr(), libc::AT_FDCWD, dst.as_ptr(), libc::RENAME_NOREPLACE) };
        if result != 0 { return report_error(ui, &advice(&std::io::Error::last_os_error())); }
        st.borrow_mut().selected_path = Some(target);
        rebuild_ui(st, ui);
    }
}

fn trash_file(st: &Rc<RefCell<AppState>>, ui: &Rc<UiRefs>, path: &Path) {
    let dlg = gtk::MessageDialog::new(Some(&ui.window),gtk::DialogFlags::MODAL,
        gtk::MessageType::Question,gtk::ButtonsType::YesNo,
        &format!("Переместить «{}» в корзину?", path.file_name().unwrap_or_default().to_string_lossy()));
    let yes = dlg.run() == gtk::ResponseType::Yes;
    dlg.hide();
    dlg.close();
    if yes {
        match gtk::gio::File::for_path(path).trash(gtk::gio::Cancellable::NONE) {
            Ok(()) => rebuild_ui(st, ui),
            Err(e) => report_error(ui, &format!("Не удалось переместить в корзину. Файл сохранён. {}", e)),
        }
    }
}

fn navigate_to(state: &Rc<RefCell<AppState>>, ui: &Rc<UiRefs>, target: PathBuf) {
    if let Err(e) = fs::read_dir(&target) { return report_error(ui,&advice(&e)); }
    {
        let mut st = state.borrow_mut();
        if st.current_dir != target {
            let next_idx = st.history_idx + 1;
            st.history.truncate(next_idx);
            st.history.push(target.clone());
            st.history_idx = st.history.len() - 1;
            st.current_dir = target;
            st.page=0;
            st.selected_path = None;
        }
    }
    rebuild_ui(state, ui);
}

fn main() {
    gtk::init().expect("Failed to initialize GTK3");

    let start_dir = std::env::args()
        .nth(1)
        .map(PathBuf::from)
        .filter(|p| p.is_dir())
        .unwrap_or_else(|| PathBuf::from(std::env::var("HOME").unwrap_or_else(|_| "/home/vitro".into())));

    let provider = gtk::CssProvider::new();
    let _ = provider.load_from_data(CSS.as_bytes());
    if let Some(screen) = gdk::Screen::default() {
        gtk::StyleContext::add_provider_for_screen(&screen, &provider, gtk::STYLE_PROVIDER_PRIORITY_APPLICATION);
    }

    gtk::glib::set_prgname(Some("Vitro-files"));
    let window = gtk::Window::new(gtk::WindowType::Toplevel);
    window.set_title("Файлы Vitro");
    window.set_role("Vitro-files");
    window.style_context().add_class("vitro-files");
    window.set_decorated(false);
    window.set_default_size(1100, 670);
    window.set_position(gtk::WindowPosition::Center);
    window.set_app_paintable(true);
    if let Some(visual) = WidgetExt::screen(&window).and_then(|s| s.rgba_visual()) {
        window.set_visual(Some(&visual));
    }
    window.connect_draw(|w, cr| {
        let a = w.allocation();
        draw_glass(cr, a.width() as f64, a.height() as f64);
        gtk::glib::Propagation::Proceed
    });

    let state = Rc::new(RefCell::new(AppState {
        current_dir: start_dir.clone(),
        history: vec![start_dir.clone()],
        history_idx: 0,
        show_hidden: false,
        grid_mode: true,
        filter: String::new(),
        catalog: Vec::new(),
        page: 0,
        last_click: None,
        selected_path: None,
    }));

    let root = gtk::Box::new(gtk::Orientation::Vertical, 0);
    window.add(&root);

    // Custom Glass Headerbar (drag-to-move + nav + breadcrumbs + search + window controls)
    let hdr_ev = gtk::EventBox::new();
    hdr_ev.set_visible_window(false);
    {
        let win_c = window.clone();
        hdr_ev.connect_button_press_event(move |_, ev| {
            if ev.button() == 1 {
                let (rx, ry) = ev.root();
                win_c.begin_move_drag(1, rx as i32, ry as i32, ev.time());
            }
            gtk::glib::Propagation::Proceed
        });
    }
    let header = gtk::Box::new(gtk::Orientation::Horizontal, 8);
    header.style_context().add_class("vf-header");
    hdr_ev.add(&header);

    let b_back = gtk::Button::with_label("←");
    b_back.style_context().add_class("vf-nav-btn");
    let b_fwd = gtk::Button::with_label("→");
    b_fwd.style_context().add_class("vf-nav-btn");
    let b_up = gtk::Button::with_label("↑");
    b_up.style_context().add_class("vf-nav-btn");

    header.pack_start(&b_back, false, false, 0);
    header.pack_start(&b_fwd, false, false, 0);
    header.pack_start(&b_up, false, false, 0);

    let crumbs_box = gtk::Box::new(gtk::Orientation::Horizontal, 4);
    header.pack_start(&crumbs_box, true, true, 6);

    let search = gtk::Entry::new();
    search.set_placeholder_text(Some("Фильтр..."));
    search.set_width_chars(16);
    search.style_context().add_class("vf-search");
    header.pack_start(&search, false, false, 0);

    let b_view = gtk::Button::with_label("⊞ Сетка");
    b_view.style_context().add_class("vf-nav-btn");
    let b_hid = gtk::Button::with_label(".*");
    b_hid.set_tooltip_text(Some("Показать/скрыть скрытые файлы"));
    b_hid.style_context().add_class("vf-nav-btn");
    let b_new = gtk::Button::with_label("+ Папка");
    b_new.style_context().add_class("vf-nav-btn");
    header.pack_start(&b_view, false, false, 0);
    header.pack_start(&b_hid, false, false, 0);
    header.pack_start(&b_new, false, false, 0);

    // Sculpted minimal window buttons
    let b_min = gtk::Button::with_label("─");
    b_min.style_context().add_class("vf-win-btn");
    let b_max = gtk::Button::with_label("□");
    b_max.style_context().add_class("vf-win-btn");
    let b_cls = gtk::Button::with_label("×");
    b_cls.style_context().add_class("vf-win-btn");
    b_cls.style_context().add_class("vf-win-close");
    {
        let w1 = window.clone();
        b_min.connect_clicked(move |_| w1.iconify());
        let w2 = window.clone();
        b_max.connect_clicked(move |_| {
            if w2.is_maximized() { w2.unmaximize(); } else { w2.maximize(); }
        });
        b_cls.connect_clicked(|_| gtk::main_quit());
    }
    header.pack_end(&b_cls, false, false, 0);
    header.pack_end(&b_max, false, false, 0);
    header.pack_end(&b_min, false, false, 4);

    root.pack_start(&hdr_ev, false, false, 0);

    // 3-Pane Body (Left Places Sidebar | Center Glass Grid/List | Right Live Inspector)
    let body = gtk::Box::new(gtk::Orientation::Horizontal, 0);
    root.pack_start(&body, true, true, 0);

    // Left Sidebar
    let sidebar = gtk::Box::new(gtk::Orientation::Vertical, 6);
    sidebar.set_size_request(210, -1);
    sidebar.style_context().add_class("vf-sidebar");

    let brand_row = gtk::Box::new(gtk::Orientation::Horizontal, 6);
    let brand_lbl = gtk::Label::new(Some("❖ Файлы"));
    brand_lbl.style_context().add_class("vf-brand");
    let rust_pill = gtk::Label::new(Some("RUST"));
    rust_pill.style_context().add_class("vf-rust-badge");
    brand_row.pack_start(&brand_lbl, false, false, 0);
    brand_row.pack_end(&rust_pill, false, false, 0);
    sidebar.pack_start(&brand_row, false, false, 4);

    let pl_hdr = gtk::Label::new(Some("МЕСТА"));
    pl_hdr.set_xalign(0.0);
    pl_hdr.style_context().add_class("vf-sec-hdr");
    sidebar.pack_start(&pl_hdr, false, false, 2);

    let home_str = std::env::var("HOME").unwrap_or_else(|_| "/home/vitro".into());
    let home_path = PathBuf::from(&home_str);
    let places_defs = vec![
        ("⌂  Домашняя папка", home_path.clone()),
        ("◈  Документы", home_path.join("Документы")),
        ("↓  Загрузки", home_path.join("Загрузки")),
        ("◩  Изображения", home_path.join("Изображения")),
        ("✦  Обои Vitro", PathBuf::from("/usr/share/backgrounds/vitro")),
        ("⌘  Навыки и MCP", PathBuf::from("/etc/vitro")),
        ("/  Корень системы", PathBuf::from("/")),
    ];

    let mut places_btns = Vec::new();
    for (lbl, p) in places_defs {
        let btn = gtk::Button::with_label(lbl);
        if let Some(ch) = btn.child().and_then(|c| c.downcast::<gtk::Label>().ok()) {
            ch.set_xalign(0.0);
        }
        btn.style_context().add_class("vf-place");
        sidebar.pack_start(&btn, false, false, 0);
        places_btns.push((p, btn));
    }

    let trash = gtk::Button::with_label("Корзина");
    trash.style_context().add_class("vf-place");
    trash.set_tooltip_text(Some("Вернуть файл можно перемещением в исходную папку"));
    trash.connect_clicked(move |_| {
        let path = gtk::glib::user_data_dir().join("Trash/files");
        if fs::create_dir_all(&path).is_ok() {
            let _ = launch(Command::new("pcmanfm").arg(&path));
        }
    });
    sidebar.pack_start(&trash, false, false, 0);
    let more = gtk::Button::with_label("Ещё действия…");
    more.set_tooltip_text(Some("Копирование, перенос и выбор нескольких файлов в PCManFM"));
    more.style_context().add_class("vf-place");
    let file_state = Rc::clone(&state);
    more.connect_clicked(move |_| {
        let _ = launch(Command::new("pcmanfm").arg(&file_state.borrow().current_dir));
    });
    sidebar.pack_start(&more, false, false, 0);
    // Disk usage glass card at bottom of sidebar (Spacedrive style)
    let disk_card = gtk::Box::new(gtk::Orientation::Vertical, 5);
    disk_card.style_context().add_class("vf-card");
    let dk_hdr = gtk::Label::new(Some("ХРАНИЛИЩЕ"));
    dk_hdr.set_xalign(0.0);
    dk_hdr.style_context().add_class("vf-sec-hdr");
    let disk_bar = gtk::ProgressBar::new();
    let disk_lbl = gtk::Label::new(Some("..."));
    disk_lbl.set_xalign(0.0);
    disk_lbl.style_context().add_class("vf-dim");
    disk_card.pack_start(&dk_hdr, false, false, 0);
    disk_card.pack_start(&disk_bar, false, false, 0);
    disk_card.pack_start(&disk_lbl, false, false, 0);
    sidebar.pack_end(&disk_card, false, false, 0);

    body.pack_start(&sidebar, false, false, 0);

    // Center Scrolled Directory View
    let scroller = gtk::ScrolledWindow::new(gtk::Adjustment::NONE, gtk::Adjustment::NONE);
    scroller.set_policy(gtk::PolicyType::Never, gtk::PolicyType::Automatic);
    let content_box = gtk::Box::new(gtk::Orientation::Vertical, 8);
    content_box.set_margin_top(14);
    content_box.set_margin_bottom(14);
    content_box.set_margin_start(16);
    content_box.set_margin_end(16);
    scroller.add(&content_box);
    body.pack_start(&scroller, true, true, 0);

    // Right Inspector Pane
    let inspector_box = gtk::Box::new(gtk::Orientation::Vertical, 8);
    inspector_box.set_size_request(260, -1);
    inspector_box.style_context().add_class("vf-inspector");
    body.pack_end(&inspector_box, false, false, 0);

    // Bottom Statusbar
    let statusbar = gtk::Box::new(gtk::Orientation::Horizontal, 8);
    statusbar.style_context().add_class("vf-statusbar");
    let status_left = gtk::Label::new(Some(""));
    let status_right = gtk::Label::new(Some(""));
    status_right.set_ellipsize(gtk::pango::EllipsizeMode::Middle);
    status_right.set_max_width_chars(52);
    statusbar.pack_start(&status_left, false, false, 0);
    statusbar.pack_end(&status_right, false, false, 0);
    root.pack_end(&statusbar, false, false, 0);

    let ui = Rc::new(UiRefs {
        window: window.clone(),
        crumbs_box,
        content_box,
        inspector_box,
        status_left,
        status_right,
        places_btns,
        disk_bar,
        disk_lbl,
        highlight: RefCell::new(None),
    });

    // Wire sidebar places
    for (p, btn) in &ui.places_btns {
        let st_c = Rc::clone(&state);
        let ui_c = Rc::clone(&ui);
        let target = p.clone();
        btn.connect_clicked(move |_| navigate_to(&st_c, &ui_c, target.clone()));
    }

    // Wire toolbar controls
    {
        let st_c = Rc::clone(&state);
        let ui_c = Rc::clone(&ui);
        b_back.connect_clicked(move |_| {
            {
                let mut st = st_c.borrow_mut();
                if st.history_idx > 0 {
                    st.history_idx -= 1;
                    st.page=0;
                    st.current_dir = st.history[st.history_idx].clone();
                    st.selected_path = None;
                }
            }
            rebuild_ui(&st_c, &ui_c);
        });
    }
    {
        let st_c = Rc::clone(&state);
        let ui_c = Rc::clone(&ui);
        b_fwd.connect_clicked(move |_| {
            {
                let mut st = st_c.borrow_mut();
                if st.history_idx + 1 < st.history.len() {
                    st.history_idx += 1;
                    st.page=0;
                    st.current_dir = st.history[st.history_idx].clone();
                    st.selected_path = None;
                }
            }
            rebuild_ui(&st_c, &ui_c);
        });
    }
    {
        let st_c = Rc::clone(&state);
        let ui_c = Rc::clone(&ui);
        b_up.connect_clicked(move |_| {
            let parent = st_c.borrow().current_dir.parent().map(|p| p.to_path_buf());
            if let Some(p) = parent {
                navigate_to(&st_c, &ui_c, p);
            }
        });
    }
    {
        let st_c = Rc::clone(&state);
        let ui_c = Rc::clone(&ui);
        search.connect_changed(move |e| {
            st_c.borrow_mut().filter = e.text().to_string();
            st_c.borrow_mut().selected_path=None;
            st_c.borrow_mut().page=0;
            render_page(&st_c, &ui_c);
        });
    }
    {
        let st_c = Rc::clone(&state);
        let ui_c = Rc::clone(&ui);
        b_view.connect_clicked(move |b| {
            let gm = {
                let mut st = st_c.borrow_mut();
                st.grid_mode = !st.grid_mode;
                st.grid_mode
            };
            b.set_label(if gm { "⊞ Сетка" } else { "☰ Список" });
            rebuild_ui(&st_c, &ui_c);
        });
    }
    {
        let st_c = Rc::clone(&state);
        let ui_c = Rc::clone(&ui);
        b_hid.connect_clicked(move |_| {
            {
                let mut st = st_c.borrow_mut();
                st.show_hidden = !st.show_hidden;
            }
            rebuild_ui(&st_c, &ui_c);
        });
    }
    {
        let st_c = Rc::clone(&state);
        let ui_c = Rc::clone(&ui);
        b_new.connect_clicked(move |_| {
            if let Some(name) = text_input(&ui_c, "Новая папка", "") {
                if !valid_name(&name) { return report_error(&ui_c, "Введите имя без разделителей пути."); }
                let target = st_c.borrow().current_dir.join(name);
                if let Err(e) = fs::create_dir(&target) { return report_error(&ui_c, &advice(&e)); }
                st_c.borrow_mut().selected_path = Some(target);
                rebuild_ui(&st_c, &ui_c);
            }
        });
    }

    {
        let (st, view) = (Rc::clone(&state), Rc::clone(&ui));
        window.connect_key_press_event(move |_, ev| {
            use gdk::keys::constants as key;
            use gtk::glib::Propagation::{Proceed, Stop};
            let k = ev.keyval();
            let ctrl = ev.state().contains(gdk::ModifierType::CONTROL_MASK);
            let alt = ev.state().contains(gdk::ModifierType::MOD1_MASK);
            let selected = st.borrow().selected_path.clone();
            if ctrl && k == key::f { search.grab_focus(); search.select_region(0, -1); }
            else if ctrl && k == key::h { b_hid.emit_clicked(); }
            else if ctrl && k == key::l {
                let current = st.borrow().current_dir.clone();
                if let Some(path) = text_input(&view,"Перейти в папку",&current.to_string_lossy()) {
                    let target = current.join(path);
                    if target.is_dir() {
                        search.set_text("");
                        navigate_to(&st,&view,target);
                    } else { report_error(&view, "Папка не найдена. Проверьте путь и нажмите Ctrl+L для повтора."); }
                }
            }
            else if ctrl && (k == key::N || k == key::n) && ev.state().contains(gdk::ModifierType::SHIFT_MASK) { b_new.emit_clicked(); }
            else if alt && k == key::Left { b_back.emit_clicked(); }
            else if alt && k == key::Right { b_fwd.emit_clicked(); }
            else if alt && k == key::Up { b_up.emit_clicked(); }
            else if k == key::F5 { rebuild_ui(&st, &view); }
            else if k == key::Escape { search.set_text(""); gtk::prelude::GtkWindowExt::set_focus(&view.window, gtk::Widget::NONE); }
            else if k == key::Return {
                if let Some(path) = selected {
                    if path.is_dir() { search.set_text(""); navigate_to(&st,&view,path); }
                    else { open_document(&path); }
                }
            }
            else if search.has_focus() { return Proceed; }
            else if k == key::F2 {
                if let Some(path) = selected { rename_file(&st,&view,&path); }
            }
            else if k == key::Delete {
                if let Some(path) = selected { trash_file(&st,&view,&path); }
            }
            else { return Proceed; }
            Stop
        });
    }

    window.connect_delete_event(|_, _| {
        gtk::main_quit();
        gtk::glib::Propagation::Proceed
    });

    rebuild_ui(&state, &ui);
    window.show_all();
    gtk::main();
}
