use std::cell::{Cell, RefCell};
use std::collections::{HashMap, HashSet};
use std::fs::{self, File, OpenOptions};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::sync::atomic::{AtomicU64, Ordering};

use serde::{Deserialize, Serialize};

use webkit6::{gtk, prelude::*};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
struct DownloadRecord {
    filename: String,
    bytes: u64,
}

const MAX_HISTORY: usize = 50;
const MAX_HISTORY_BYTES: u64 = 64 * 1024;
static HISTORY_TEMP_SEQUENCE: AtomicU64 = AtomicU64::new(0);

fn show_alert(message: &str, detail: &str) {
    let parent = gtk::Application::default().active_window();
    gtk::AlertDialog::builder()
        .message(message)
        .detail(detail)
        .modal(true)
        .build()
        .show(parent.as_ref());
}

fn choose_alert(
    message: &str,
    detail: &str,
    buttons: &[&str],
    callback: impl FnOnce(Result<i32, gtk::glib::Error>) + 'static,
) {
    let parent = gtk::Application::default().active_window();
    gtk::AlertDialog::builder()
        .message(message)
        .detail(detail)
        .buttons(buttons.to_vec())
        .default_button(0)
        .cancel_button(0)
        .modal(true)
        .build()
        .choose(parent.as_ref(), None::<&gtk::gio::Cancellable>, callback);
}

fn history_path() -> Result<PathBuf, String> {
    crate::profile::download_history_path()
}

fn read_history_file(path: &Path) -> Result<Vec<DownloadRecord>, String> {
    let metadata = fs::symlink_metadata(path).map_err(|error| error.to_string())?;
    if metadata.file_type().is_symlink() || !metadata.is_file() {
        return Err("El historial de descargas no es un archivo regular seguro".to_string());
    }

    let file = File::open(path).map_err(|error| error.to_string())?;
    let opened = file.metadata().map_err(|error| error.to_string())?;
    if !opened.is_file() || opened.len() > MAX_HISTORY_BYTES {
        return Err("El historial de descargas supera el límite o no es regular".to_string());
    }

    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        let current = fs::symlink_metadata(path).map_err(|error| error.to_string())?;
        if current.file_type().is_symlink()
            || current.dev() != opened.dev()
            || current.ino() != opened.ino()
        {
            return Err("El historial de descargas cambió durante su apertura".to_string());
        }
    }

    let mut bytes = Vec::with_capacity(opened.len() as usize);
    file.take(MAX_HISTORY_BYTES + 1)
        .read_to_end(&mut bytes)
        .map_err(|error| error.to_string())?;
    if bytes.len() as u64 > MAX_HISTORY_BYTES {
        return Err("El historial de descargas supera 64 KiB".to_string());
    }
    serde_json::from_slice(&bytes)
        .map_err(|error| format!("Historial de descargas inválido: {error}"))
}

fn load_history() -> Result<Vec<DownloadRecord>, String> {
    let path = history_path()
        .map_err(|error| format!("No se pudo preparar la ubicación del historial: {error}"))?;
    match fs::symlink_metadata(&path) {
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            return Ok(Vec::new());
        }
        Err(error) => return Err(format!("No se pudo inspeccionar el historial: {error}")),
        Ok(_) => {}
    }
    let mut records = read_history_file(&path)?;

    records.retain(|record| {
        let filename = safe_filename(&record.filename);
        filename == record.filename
            && downloads_directory()
                .map(|directory| is_regular_file(&directory.join(&filename)))
                .unwrap_or(false)
    });
    records.truncate(MAX_HISTORY);
    Ok(records)
}

fn save_history(records: &[DownloadRecord]) -> Result<(), String> {
    let path = history_path()
        .map_err(|error| format!("No se pudo preparar la ubicación del historial: {error}"))?;
    let contents = serde_json::to_vec_pretty(records).map_err(|error| error.to_string())?;
    if contents.len() as u64 > MAX_HISTORY_BYTES {
        return Err("El historial supera el límite de 64 KiB".to_string());
    }

    // Never replace a symlink, special file, or malformed history silently.
    match fs::symlink_metadata(&path) {
        Ok(metadata) if metadata.file_type().is_symlink() || !metadata.is_file() => {
            return Err("El historial no es un archivo regular seguro".to_string());
        }
        Ok(_) if read_history_file(&path).is_err() => {
            return Err(
                "El historial existente es inválido y se conserva sin sobrescribirlo".to_string(),
            );
        }
        Ok(_) => {}
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
        Err(error) => return Err(error.to_string()),
    }

    let Some(parent) = path.parent() else {
        return Err("No se pudo localizar la carpeta del historial".to_string());
    };
    let Some(filename) = path.file_name() else {
        return Err("La ruta del historial no tiene nombre de archivo".to_string());
    };
    let mut temporary = None;
    for _ in 0..32 {
        let sequence = HISTORY_TEMP_SEQUENCE.fetch_add(1, Ordering::Relaxed);
        let mut name = filename.to_os_string();
        name.push(format!(".{}.{}.tmp", std::process::id(), sequence));
        let candidate = parent.join(name);
        let mut options = OpenOptions::new();
        options.write(true).create_new(true);
        #[cfg(unix)]
        {
            use std::os::unix::fs::OpenOptionsExt;
            options.mode(0o600);
        }
        match options.open(&candidate) {
            Ok(file) => {
                temporary = Some((candidate, file));
                break;
            }
            Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => continue,
            Err(error) => return Err(error.to_string()),
        }
    }
    let Some((temporary_path, mut file)) = temporary else {
        return Err("No se pudo crear un archivo temporal para el historial".to_string());
    };

    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        if file
            .set_permissions(fs::Permissions::from_mode(0o600))
            .is_err()
        {
            let _ = fs::remove_file(&temporary_path);
            return Err(
                "No se pudieron establecer permisos privados para el historial".to_string(),
            );
        }
    }

    if file.write_all(&contents).is_err() || file.sync_all().is_err() {
        let _ = fs::remove_file(&temporary_path);
        return Err("No se pudo escribir o sincronizar el historial".to_string());
    }
    drop(file);

    // Rename replaces the directory entry atomically; it does not follow a
    // destination symlink if one appears after the validation above.
    if let Err(error) = fs::rename(&temporary_path, &path) {
        let _ = fs::remove_file(&temporary_path);
        return Err(format!("No se pudo publicar el historial: {error}"));
    }
    if let Ok(directory) = OpenOptions::new().read(true).open(parent) {
        let _ = directory.sync_all();
    }
    Ok(())
}

fn remember_download(
    records: &Rc<RefCell<Vec<DownloadRecord>>>,
    filename: String,
    bytes: u64,
) -> Result<(), String> {
    let filename = safe_filename(&filename);
    let mut updated = records.borrow().clone();
    updated.retain(|record| record.filename != filename);
    updated.insert(0, DownloadRecord { filename, bytes });
    updated.truncate(MAX_HISTORY);
    save_history(&updated)?;
    *records.borrow_mut() = updated;
    Ok(())
}

fn show_history_error(error: &str) {
    show_alert("No se pudo actualizar el historial de descargas", error);
}

fn show_open_error(error: gtk::glib::Error) {
    show_alert("No se pudo abrir el archivo", &error.to_string());
}

fn confirm_and_open_file(path: PathBuf) {
    if !is_regular_file(&path) {
        return;
    }
    let filename = path
        .file_name()
        .and_then(|value| value.to_str())
        .unwrap_or("archivo descargado")
        .to_string();
    let detail = format!(
        "{filename}\nSe abrirá con la aplicación predeterminada del escritorio. Abre únicamente archivos en los que confíes."
    );
    choose_alert(
        "¿Abrir este archivo?",
        &detail,
        &["Cancelar", "Abrir"],
        move |response| {
            if response == Ok(1) && is_regular_file(&path) {
                let uri = gtk::gio::File::for_path(&path).uri();
                gtk::gio::AppInfo::launch_default_for_uri_async(
                    uri.as_str(),
                    None::<&gtk::gio::AppLaunchContext>,
                    None::<&gtk::gio::Cancellable>,
                    move |result| {
                        if let Err(error) = result {
                            show_open_error(error);
                        }
                    },
                );
            }
        },
    );
}

fn format_size(bytes: u64) -> String {
    const UNITS: [&str; 4] = ["B", "KB", "MB", "GB"];
    if bytes < 1024 {
        return format!("{bytes} B");
    }
    let mut value = bytes as f64;
    let mut unit = 0usize;
    while value >= 1024.0 && unit < UNITS.len() - 1 {
        value /= 1024.0;
        unit += 1;
    }
    format!("{value:.1} {}", UNITS[unit])
}

fn icon_action_button(icon_name: &str, tooltip: &str) -> gtk::Button {
    let button = gtk::Button::new();
    let image = gtk::Image::from_icon_name(icon_name);
    image.set_pixel_size(17);
    button.set_child(Some(&image));
    button.set_tooltip_text(Some(tooltip));
    button.add_css_class("flat");
    button.add_css_class("kalsit-panel-action");
    button
}

fn update_download_empty_state(list: &gtk::Box, query: &str) {
    let mut child = list.first_child();
    let mut has_visible_rows = false;
    while let Some(widget) = child {
        let next = widget.next_sibling();
        if widget.has_css_class("kalsit-empty-state") {
            list.remove(&widget);
        } else if widget.is_visible() {
            has_visible_rows = true;
        }
        child = next;
    }
    if !has_visible_rows {
        let state = gtk::Box::new(gtk::Orientation::Vertical, 8);
        state.add_css_class("kalsit-empty-state");
        state.set_halign(gtk::Align::Center);
        state.set_valign(gtk::Align::Center);
        state.set_margin_top(28);
        state.set_margin_bottom(28);
        let icon = gtk::Image::from_icon_name("folder-download-symbolic");
        icon.set_pixel_size(30);
        icon.add_css_class("dim-label");
        let message = if query.trim().is_empty() {
            "Tus descargas aparecerán aquí."
        } else {
            "No hay descargas que coincidan con esta búsqueda."
        };
        let label = gtk::Label::new(Some(message));
        label.set_wrap(true);
        label.set_justify(gtk::Justification::Center);
        label.add_css_class("dim-label");
        state.append(&icon);
        state.append(&label);
        list.append(&state);
    }
}

fn apply_download_filter(list: &gtk::Box, query: &str) {
    let query = query.trim().to_lowercase();
    let mut child = list.first_child();
    while let Some(row) = child {
        let next = row.next_sibling();
        if !row.has_css_class("kalsit-empty-state") {
            let name = row.widget_name().to_lowercase();
            row.set_visible(query.is_empty() || name.contains(&query));
        }
        child = next;
    }
    update_download_empty_state(list, &query);
}

fn append_history_row(
    list: &gtk::Box,
    record: &DownloadRecord,
    history: &Rc<RefCell<Vec<DownloadRecord>>>,
    filter: &Rc<RefCell<String>>,
) {
    let row = gtk::Box::new(gtk::Orientation::Horizontal, 8);
    row.set_widget_name(&record.filename);
    row.add_css_class("download-history-row");
    row.add_css_class("kalsit-panel-row");
    let icon = gtk::Image::from_icon_name("text-x-generic-symbolic");
    icon.set_pixel_size(20);

    let details = gtk::Box::new(gtk::Orientation::Vertical, 2);
    details.set_hexpand(true);
    details.set_valign(gtk::Align::Center);
    let name = gtk::Label::new(Some(&record.filename));
    name.set_xalign(0.0);
    name.set_ellipsize(gtk::pango::EllipsizeMode::End);
    name.set_max_width_chars(26);
    name.add_css_class("kalsit-panel-primary");
    let size = gtk::Label::new(Some(&format_size(record.bytes)));
    size.set_xalign(0.0);
    size.add_css_class("kalsit-panel-secondary");
    details.append(&name);
    details.append(&size);

    let filename = record.filename.clone();
    let open = icon_action_button("document-open-symbolic", "Abrir archivo");
    open.set_sensitive(
        downloads_directory().is_some_and(|directory| is_regular_file(&directory.join(&filename))),
    );
    let open_filename = filename.clone();
    open.connect_clicked(move |_| {
        let Some(directory) = downloads_directory() else {
            return;
        };
        confirm_and_open_file(directory.join(&open_filename));
    });

    let folder = icon_action_button("folder-open-symbolic", "Mostrar carpeta");
    folder.set_sensitive(
        downloads_directory().is_some_and(|directory| is_regular_file(&directory.join(&filename))),
    );
    folder.connect_clicked(move |_| {
        let Some(directory) = downloads_directory() else {
            return;
        };
        if !is_regular_file(&directory.join(&filename)) {
            return;
        }
        let uri = gtk::gio::File::for_path(&directory).uri();
        gtk::gio::AppInfo::launch_default_for_uri_async(
            uri.as_str(),
            None::<&gtk::gio::AppLaunchContext>,
            None::<&gtk::gio::Cancellable>,
            move |result| {
                if let Err(error) = result {
                    show_open_error(error);
                }
            },
        );
    });

    let remove = icon_action_button("user-trash-symbolic", "Quitar del historial");
    let history_for_remove = Rc::clone(history);
    let filename_for_remove = record.filename.clone();
    let list_for_remove = list.downgrade();
    let row_for_remove = row.downgrade();
    let filter_for_remove = Rc::clone(filter);
    remove.connect_clicked(move |_| {
        let mut updated = history_for_remove.borrow().clone();
        updated.retain(|entry| entry.filename != filename_for_remove);
        match save_history(&updated) {
            Ok(()) => {
                *history_for_remove.borrow_mut() = updated;
                if let (Some(list), Some(row)) =
                    (list_for_remove.upgrade(), row_for_remove.upgrade())
                {
                    list.remove(&row);
                    apply_download_filter(&list, &filter_for_remove.borrow());
                }
            }
            Err(error) => show_history_error(&error),
        }
    });

    row.append(&icon);
    row.append(&details);
    row.append(&open);
    row.append(&folder);
    row.append(&remove);
    list.append(&row);
}

/// Check the directory entry itself, including dangling symbolic links.
fn path_entry_exists(path: &Path) -> bool {
    fs::symlink_metadata(path).is_ok()
}

/// Treat downloaded files as regular directory entries; do not follow symlinks.
fn is_regular_file(path: &Path) -> bool {
    fs::symlink_metadata(path)
        .map(|metadata| metadata.file_type().is_file())
        .unwrap_or(false)
}

fn downloads_directory() -> Option<PathBuf> {
    gtk::glib::user_special_dir(gtk::glib::UserDirectory::Downloads).filter(|path| path.is_dir())
}

fn is_filename_format_control(ch: char) -> bool {
    matches!(
        ch,
        '\u{061c}'
            | '\u{200e}'..='\u{200f}'
            | '\u{202a}'..='\u{202e}'
            | '\u{2066}'..='\u{2069}'
    )
}

fn safe_filename(suggested: &str) -> String {
    let name = Path::new(suggested)
        .file_name()
        .and_then(|name| name.to_str())
        .unwrap_or_default();

    let cleaned: String = name
        .chars()
        .map(|ch| {
            if ch.is_control()
                || is_filename_format_control(ch)
                || matches!(ch, '/' | '\\' | ':' | '*' | '?' | '"' | '<' | '>' | '|')
            {
                '_'
            } else {
                ch
            }
        })
        .collect();

    // Keep below common filesystem component limits, counting UTF-8 bytes.
    let mut cleaned = cleaned.trim().trim_matches('.').to_string();
    while cleaned.len() > 240 {
        cleaned.pop();
    }
    let cleaned = cleaned.trim().trim_matches('.');
    if cleaned.is_empty() || cleaned == "." || cleaned == ".." {
        "download".to_string()
    } else {
        cleaned.to_string()
    }
}

fn trim_completed_rows(list: &gtk::Box, max_rows: usize) {
    let mut count: usize = 0;
    let mut child = list.first_child();
    let mut completed = Vec::new();

    while let Some(widget) = child {
        count += 1;
        if widget.has_css_class("download-finished") {
            completed.push(widget.clone());
        }
        child = widget.next_sibling();
    }

    let mut excess = count.saturating_sub(max_rows);
    for widget in completed {
        if excess == 0 {
            break;
        }
        list.remove(&widget);
        excess -= 1;
    }
}

fn available_destination_with_reservations(
    directory: &Path,
    suggested: &str,
    reserved: &HashSet<PathBuf>,
) -> PathBuf {
    let filename = safe_filename(suggested);
    let original = Path::new(&filename);
    let stem = original
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("download");
    let extension = original.extension().and_then(|s| s.to_str());

    let candidate = directory.join(&filename);
    if !path_entry_exists(&candidate) && !reserved.contains(&candidate) {
        return candidate;
    }

    for index in 1_u32.. {
        let renamed = match extension {
            Some(extension) if !extension.is_empty() => {
                format!("{stem} ({index}).{extension}")
            }
            _ => format!("{stem} ({index})"),
        };
        let candidate = directory.join(renamed);
        if !path_entry_exists(&candidate) && !reserved.contains(&candidate) {
            return candidate;
        }
    }
    unreachable!("the filename search space is exhausted")
}

#[cfg(test)]
fn absolute_download_destination(directory: &Path, suggested: &str) -> Result<PathBuf, String> {
    let canonical_directory = directory
        .canonicalize()
        .map_err(|error| format!("No se pudo resolver la carpeta de descarga: {error}"))?;
    if !canonical_directory.is_dir() {
        return Err("La ubicación de descarga no es un directorio.".to_string());
    }
    Ok(available_destination_with_reservations(
        &canonical_directory,
        suggested,
        &HashSet::new(),
    ))
}

#[cfg(test)]
fn available_destination(directory: &Path, suggested: &str) -> PathBuf {
    available_destination_with_reservations(directory, suggested, &HashSet::new())
}

/// Resolve the downloads directory before handing a destination to WebKit.
/// WebKitDownload::set_destination requires an absolute filesystem path.
/// Attaches a session-owned download manager to a GTK list.
///
/// The manager retains active WebKit Download objects independently of their
/// originating WebViews. Closing a tab therefore does not cancel its transfer.
#[allow(clippy::too_many_arguments)] // La API conecta explícitamente los widgets del panel de descargas.
pub fn attach(
    session: &webkit6::NetworkSession,
    list: &gtk::Box,
    indicator: &gtk::Spinner,
    label: &gtk::Label,
    status_button: &gtk::Button,
    status_spinner: &gtk::Spinner,
    status_label: &gtk::Label,
    toast_popover: &gtk::Popover,
    toast_title: &gtk::Label,
    toast_detail: &gtk::Label,
) {
    let active: Rc<std::cell::RefCell<HashMap<u64, webkit6::Download>>> =
        Rc::new(std::cell::RefCell::new(HashMap::new()));
    let reserved_destinations: Rc<RefCell<HashSet<PathBuf>>> =
        Rc::new(RefCell::new(HashSet::new()));
    let next_id = Rc::new(Cell::new(1_u64));
    let status_generation = Rc::new(Cell::new(0_u64));

    while let Some(child) = list.first_child() {
        list.remove(&child);
    }
    list.set_width_request(356);
    list.add_css_class("kalsit-data-panel");
    list.set_margin_top(12);
    list.set_margin_bottom(12);
    list.set_margin_start(12);
    list.set_margin_end(12);

    let heading = gtk::Label::new(Some("Descargas"));
    heading.set_xalign(0.0);
    heading.add_css_class("title-4");
    list.append(&heading);

    let search = gtk::Entry::new();
    search.set_placeholder_text(Some("Buscar"));
    search.set_icon_from_icon_name(
        gtk::EntryIconPosition::Primary,
        Some("system-search-symbolic"),
    );
    search.add_css_class("kalsit-panel-search");
    list.append(&search);

    let rows = gtk::Box::new(gtk::Orientation::Vertical, 5);
    rows.set_hexpand(true);
    let scroller = gtk::ScrolledWindow::new();
    scroller.set_policy(gtk::PolicyType::Never, gtk::PolicyType::Automatic);
    scroller.set_min_content_height(72);
    scroller.set_max_content_height(420);
    scroller.set_propagate_natural_height(true);
    scroller.set_child(Some(&rows));
    scroller.add_css_class("kalsit-panel-scroll");
    list.append(&scroller);

    let weak_list = rows.downgrade();
    let filter = Rc::new(RefCell::new(String::new()));
    let filter_for_search = Rc::clone(&filter);
    let rows_for_search = rows.downgrade();
    search.connect_changed(move |entry| {
        *filter_for_search.borrow_mut() = entry.text().to_string();
        if let Some(rows) = rows_for_search.upgrade() {
            apply_download_filter(&rows, &filter_for_search.borrow());
        }
    });

    let indicator_for_start = indicator.clone();
    let label_for_start = label.clone();
    let indicator_for_finish = indicator.clone();
    let label_for_finish = label.clone();
    let status_button_for_start = status_button.clone();
    let status_spinner_for_start = status_spinner.clone();
    let status_label_for_start = status_label.clone();
    let toast_popover_for_start = toast_popover.clone();
    let toast_title_for_start = toast_title.clone();
    let toast_detail_for_start = toast_detail.clone();
    let loaded_history = load_history();
    if let Err(error) = &loaded_history {
        show_history_error(error);
    }
    let history = Rc::new(RefCell::new(loaded_history.unwrap_or_default()));
    for record in history.borrow().iter() {
        append_history_row(&rows, record, &history, &filter);
    }
    apply_download_filter(&rows, &filter.borrow());

    let clear_history = gtk::Button::with_label("Borrar todo");
    clear_history.add_css_class("flat");
    clear_history.add_css_class("kalsit-panel-clear");
    clear_history.set_halign(gtk::Align::End);
    let list_for_clear = rows.downgrade();
    let history_for_clear = Rc::clone(&history);
    let filter_for_clear = Rc::clone(&filter);
    let search_for_clear = search.downgrade();
    clear_history.connect_clicked(move |_| {
        let list_for_response = list_for_clear.clone();
        let history_for_response = Rc::clone(&history_for_clear);
        let filter_for_response = Rc::clone(&filter_for_clear);
        let search_for_response = search_for_clear.clone();
        choose_alert(
            "¿Borrar todas las descargas del historial?",
            "Solo se eliminarán los registros de Kalsit. Los archivos descargados permanecerán en tu carpeta Descargas.",
            &["Cancelar", "Borrar"],
            move |response| {
                if response != Ok(1) {
                    return;
                }
                match save_history(&[]) {
                    Ok(()) => {
                        history_for_response.borrow_mut().clear();
                        *filter_for_response.borrow_mut() = String::new();
                        if let Some(search) = search_for_response.upgrade() {
                            search.set_text("");
                        }
                        if let Some(list) = list_for_response.upgrade() {
                            let mut child = list.first_child();
                            while let Some(widget) = child {
                                let next = widget.next_sibling();
                                if widget.has_css_class("download-history-row") {
                                    list.remove(&widget);
                                }
                                child = next;
                            }
                            apply_download_filter(&list, &filter_for_response.borrow());
                        }
                    }
                    Err(error) => show_history_error(&error),
                }
            },
        );
    });
    list.append(&clear_history);

    session.connect_download_started(move |_session, download| {
        let was_idle = active.borrow().is_empty();
        let id = next_id.get();
        next_id.set(id.saturating_add(1));
        active.borrow_mut().insert(id, download.clone());
        if was_idle {
            indicator_for_start.start();
            label_for_start.set_text("Descargando");
        }
        status_button_for_start.set_visible(true);
        status_spinner_for_start.start();
        status_label_for_start.set_text("Descargando");

        let row = gtk::Box::new(gtk::Orientation::Vertical, 4);
        row.set_widget_name("preparando descarga");
        row.set_margin_top(6);
        row.set_margin_bottom(6);
        let details = gtk::Box::new(gtk::Orientation::Horizontal, 6);
        let name = gtk::Label::new(Some("Preparando descarga…"));
        name.set_xalign(0.0);
        name.set_hexpand(true);
        name.set_ellipsize(gtk::pango::EllipsizeMode::Middle);
        let cancel = icon_action_button("process-stop-symbolic", "Cancelar descarga");
        let open_file = icon_action_button("document-open-symbolic", "Abrir archivo");
        open_file.set_sensitive(false);
        let show_folder = icon_action_button("folder-open-symbolic", "Mostrar carpeta");
        show_folder.set_sensitive(false);
        details.append(&name);
        details.append(&open_file);
        details.append(&show_folder);
        details.append(&cancel);

        let completed_file: Rc<RefCell<Option<PathBuf>>> = Rc::new(RefCell::new(None));
        let file_for_button = Rc::clone(&completed_file);
        open_file.connect_clicked(move |_| {
            if let Some(path) = file_for_button.borrow().clone() {
                confirm_and_open_file(path);
            }
        });
        let completed_directory: Rc<RefCell<Option<PathBuf>>> = Rc::new(RefCell::new(None));
        let directory_for_button = Rc::clone(&completed_directory);
        show_folder.connect_clicked(move |_| {
            let Some(directory) = directory_for_button.borrow().clone() else {
                return;
            };
            let folder_uri = gtk::gio::File::for_path(&directory).uri();
            gtk::gio::AppInfo::launch_default_for_uri_async(
                folder_uri.as_str(),
                None::<&gtk::gio::AppLaunchContext>,
                None::<&gtk::gio::Cancellable>,
                move |result| {
                    if let Err(error) = result {
                        show_alert(
                            "No se pudo mostrar la carpeta de descarga",
                            &error.to_string(),
                        );
                    }
                },
            );
        });
        let progress = gtk::ProgressBar::new();
        progress.set_show_text(true);
        row.append(&details);
        row.append(&progress);
        row.add_css_class("kalsit-panel-row");

        if let Some(list) = weak_list.upgrade() {
            list.append(&row);
            apply_download_filter(&list, &filter.borrow());
        }

        let failed = Rc::new(Cell::new(false));
        let cancelled_by_user = Rc::new(Cell::new(false));
        let failure_message = Rc::new(RefCell::new(None::<String>));
        let selected_destination: Rc<RefCell<Option<PathBuf>>> = Rc::new(RefCell::new(None));
        let selected_for_destination = Rc::clone(&selected_destination);
        let reservations_for_destination = Rc::clone(&reserved_destinations);
        let failed_for_destination = Rc::clone(&failed);
        let name_for_destination = name.downgrade();
        let row_for_destination = row.downgrade();
        let filter_for_destination = Rc::clone(&filter);
        let cancelled_for_destination = Rc::clone(&cancelled_by_user);
        download.connect_decide_destination(move |download, suggested| {
            let dialog = gtk::FileDialog::new();
            dialog.set_title("Guardar descarga");
            let suggested_name = safe_filename(suggested);
            dialog.set_initial_name(Some(&suggested_name));
            if let Some(directory) = downloads_directory() {
                if let Ok(directory) = fs::canonicalize(directory) {
                    if directory.is_dir() {
                        let folder = gtk::gio::File::for_path(&directory);
                        dialog.set_initial_folder(Some(&folder));
                    }
                }
            }

            let download_for_dialog = download.clone();
            let selected_for_dialog = Rc::clone(&selected_for_destination);
            let reservations_for_dialog = Rc::clone(&reservations_for_destination);
            let failed_for_dialog = Rc::clone(&failed_for_destination);
            let cancelled_for_dialog = Rc::clone(&cancelled_for_destination);
            let name_for_dialog = name_for_destination.clone();
            let row_for_dialog = row_for_destination.clone();
            let filter_for_dialog = Rc::clone(&filter_for_destination);
            let parent = gtk::Application::default().active_window();
            dialog.save(
                parent.as_ref(),
                None::<&gtk::gio::Cancellable>,
                move |result| {
                    let file = match result {
                        Ok(file) => file,
                        Err(_) => {
                            // Closing the chooser is an intentional cancellation,
                            // not a request to silently use the default folder.
                            failed_for_dialog.set(true);
                            cancelled_for_dialog.set(true);
                            if let Some(name) = name_for_dialog.upgrade() {
                                name.set_text("Descarga cancelada");
                            }
                            download_for_dialog.cancel();
                            return;
                        }
                    };

                    let Some(chosen_path) = file.path() else {
                        failed_for_dialog.set(true);
                        if let Some(name) = name_for_dialog.upgrade() {
                            name.set_text("No se pudo resolver la ruta elegida");
                        }
                        download_for_dialog.cancel();
                        return;
                    };
                    let Some(chosen_name) =
                        chosen_path.file_name().and_then(|value| value.to_str())
                    else {
                        failed_for_dialog.set(true);
                        download_for_dialog.cancel();
                        return;
                    };
                    let Some(chosen_parent) = chosen_path.parent() else {
                        failed_for_dialog.set(true);
                        download_for_dialog.cancel();
                        return;
                    };
                    let canonical_parent = match fs::canonicalize(chosen_parent) {
                        Ok(directory) if directory.is_absolute() && directory.is_dir() => directory,
                        _ => {
                            failed_for_dialog.set(true);
                            if let Some(name) = name_for_dialog.upgrade() {
                                name.set_text("La carpeta seleccionada ya no está disponible");
                            }
                            download_for_dialog.cancel();
                            return;
                        }
                    };

                    // Sanitize the chosen leaf name and never follow or replace an
                    // existing entry. If it became occupied while the dialog was
                    // open, choose the next free name in the same directory.
                    let chosen_name = safe_filename(chosen_name);
                    let proposed = canonical_parent.join(&chosen_name);
                    let destination = {
                        let mut reserved = reservations_for_dialog.borrow_mut();
                        let destination =
                            if path_entry_exists(&proposed) || reserved.contains(&proposed) {
                                available_destination_with_reservations(
                                    &canonical_parent,
                                    &chosen_name,
                                    &reserved,
                                )
                            } else {
                                proposed
                            };
                        reserved.insert(destination.clone());
                        destination
                    };
                    *selected_for_dialog.borrow_mut() = Some(destination.clone());
                    let Some(destination_path) = destination.to_str() else {
                        failed_for_dialog.set(true);
                        reservations_for_dialog.borrow_mut().remove(&destination);
                        selected_for_dialog.borrow_mut().take();
                        download_for_dialog.cancel();
                        return;
                    };

                    download_for_dialog.set_allow_overwrite(false);
                    download_for_dialog.set_destination(destination_path);
                    if let Some(name) = name_for_dialog.upgrade() {
                        name.set_text(
                            destination
                                .file_name()
                                .and_then(|value| value.to_str())
                                .unwrap_or("Descarga"),
                        );
                    }
                    if let Some(row) = row_for_dialog.upgrade() {
                        let filename = destination
                            .file_name()
                            .and_then(|value| value.to_str())
                            .unwrap_or("Descarga");
                        row.set_widget_name(filename);
                        if let Some(list) = row.parent().and_downcast::<gtk::Box>() {
                            apply_download_filter(&list, &filter_for_dialog.borrow());
                        }
                    }
                },
            );
            true
        });

        let progress_for_data = progress.downgrade();
        let name_for_data = name.downgrade();
        download.connect_received_data(move |download, _received| {
            if let Some(progress) = progress_for_data.upgrade() {
                let fraction = download.estimated_progress().clamp(0.0, 1.0);
                if fraction >= 1.0 {
                    progress.pulse();
                    progress.set_text(Some(&format!("{} bytes", download.received_data_length())));
                } else {
                    progress.set_fraction(fraction);
                    progress.set_text(Some(&format!("{:.0}%", fraction * 100.0)));
                }
            }
            if let Some(name) = name_for_data.upgrade() {
                let bytes = download.received_data_length();
                name.set_tooltip_text(Some(&format!("{bytes} bytes recibidos")));
            }
        });

        let name_for_failure = name.downgrade();
        let progress_for_failure = progress.downgrade();
        let failed_for_signal = Rc::clone(&failed);
        let cancelled_for_signal = Rc::clone(&cancelled_by_user);
        let failure_for_signal = Rc::clone(&failure_message);
        let selected_for_failure = Rc::clone(&selected_destination);
        let reservations_for_failure = Rc::clone(&reserved_destinations);
        download.connect_failed(move |_, error| {
            failed_for_signal.set(true);
            *failure_for_signal.borrow_mut() = Some(error.message().to_string());
            if let Some(path) = selected_for_failure.borrow_mut().take() {
                reservations_for_failure.borrow_mut().remove(&path);
            }
            if let Some(name) = name_for_failure.upgrade() {
                if cancelled_for_signal.get() {
                    name.set_text("Descarga cancelada");
                } else {
                    name.set_text(&format!("Descarga fallida: {}", error.message()));
                }
            }
            if let Some(progress) = progress_for_failure.upgrade() {
                progress.set_text(Some(if cancelled_for_signal.get() {
                    "Cancelada"
                } else {
                    "Error"
                }));
            }
        });

        let name_for_finish = name.downgrade();
        let progress_for_finish = progress.downgrade();
        let cancel_for_finish = cancel.downgrade();
        let show_folder_for_finish = show_folder.downgrade();
        let open_file_for_finish = open_file.downgrade();
        let file_for_finish = Rc::clone(&completed_file);
        let directory_for_finish = Rc::clone(&completed_directory);
        let row_for_finish = row.downgrade();
        let list_for_finish = weak_list.clone();
        let active_for_finish = Rc::clone(&active);
        let indicator_for_finish = indicator_for_finish.clone();
        let label_for_finish = label_for_finish.clone();
        let history_for_finish = Rc::clone(&history);
        let filter_for_finish = Rc::clone(&filter);
        let selected_for_finish = Rc::clone(&selected_destination);
        let reservations_for_finish = Rc::clone(&reserved_destinations);
        let status_button_for_finish = status_button_for_start.clone();
        let status_spinner_for_finish = status_spinner_for_start.clone();
        let status_label_for_finish = status_label_for_start.clone();
        let toast_popover_for_finish = toast_popover_for_start.clone();
        let toast_title_for_finish = toast_title_for_start.clone();
        let toast_detail_for_finish = toast_detail_for_start.clone();
        let status_generation_for_finish = Rc::clone(&status_generation);
        let failure_message_for_finish = Rc::clone(&failure_message);
        let cancelled_for_finish = Rc::clone(&cancelled_by_user);
        download.connect_finished(move |download| {
            if let Some(path) = selected_for_finish.borrow_mut().take() {
                reservations_for_finish.borrow_mut().remove(&path);
            }
            active_for_finish.borrow_mut().remove(&id);
            if active_for_finish.borrow().is_empty() {
                indicator_for_finish.stop();
                label_for_finish.set_text("Descargas");
            }
            if !failed.get() {
                // WebKitDownload::destination() returns the filesystem path
                // configured by set_destination(), not a file:// URI.
                let destination = download.destination().and_then(|value| {
                    let path = PathBuf::from(value.as_str());
                    path.is_absolute().then_some(path)
                });
                if let Some(path) = destination.as_ref() {
                    if is_regular_file(path) {
                        *file_for_finish.borrow_mut() = Some(path.clone());
                        if let Some(button) = open_file_for_finish.upgrade() {
                            button.set_sensitive(true);
                        }
                    }
                    if let Some(directory) = path.parent() {
                        *directory_for_finish.borrow_mut() = Some(directory.to_path_buf());
                        if let Some(button) = show_folder_for_finish.upgrade() {
                            button.set_sensitive(true);
                        }
                    }
                }
                if let Some(path) = destination.as_ref().filter(|path| is_regular_file(path)) {
                    if let Some(filename) = path.file_name().and_then(|name| name.to_str()) {
                        // The persisted history intentionally stores only a filename
                        // and size, not arbitrary absolute paths. Keep that history scoped
                        // to the standard Downloads directory so entries never point to a
                        // different file with the same name in another chosen folder.
                        let recorded_in_history = downloads_directory()
                            .and_then(|directory| fs::canonicalize(directory).ok())
                            .is_some_and(|directory| {
                                path.parent()
                                    .and_then(|parent| fs::canonicalize(parent).ok())
                                    .is_some_and(|parent| parent == directory)
                            });
                        let recorded_in_history = if recorded_in_history {
                            match remember_download(
                                &history_for_finish,
                                filename.to_string(),
                                download.received_data_length(),
                            ) {
                                Ok(()) => true,
                                Err(error) => {
                                    show_history_error(&error);
                                    false
                                }
                            }
                        } else {
                            false
                        };
                        if let Some(name) = name_for_finish.upgrade() {
                            name.set_text(&format!("{filename} — Completada"));
                        }
                        if let Some(row) = row_for_finish.upgrade() {
                            row.set_widget_name(filename);
                            if let Some(list) = list_for_finish.upgrade() {
                                apply_download_filter(&list, &filter_for_finish.borrow());
                            }
                        }
                        if recorded_in_history {
                            if let Some(row) = row_for_finish.upgrade() {
                                let remove = icon_action_button(
                                    "user-trash-symbolic",
                                    "Quitar del historial",
                                );
                                let history_for_remove = Rc::clone(&history_for_finish);
                                let row_for_remove = row.downgrade();
                                let list_for_remove = list_for_finish.clone();
                                let filter_for_remove = Rc::clone(&filter_for_finish);
                                let filename_for_remove = filename.to_string();
                                remove.connect_clicked(move |_| {
                                    let mut updated = history_for_remove.borrow().clone();
                                    updated.retain(|entry| entry.filename != filename_for_remove);
                                    match save_history(&updated) {
                                        Ok(()) => {
                                            *history_for_remove.borrow_mut() = updated;
                                            if let (Some(list), Some(row)) = (
                                                list_for_remove.upgrade(),
                                                row_for_remove.upgrade(),
                                            ) {
                                                list.remove(&row);
                                                apply_download_filter(
                                                    &list,
                                                    &filter_for_remove.borrow(),
                                                );
                                            }
                                        }
                                        Err(error) => show_history_error(&error),
                                    }
                                });
                                if let Some(details) = row
                                    .first_child()
                                    .and_then(|child| child.downcast::<gtk::Box>().ok())
                                {
                                    details.append(&remove);
                                }
                                row.add_css_class("download-history-row");
                            }
                        }
                    }
                } else if let Some(name) = name_for_finish.upgrade() {
                    name.set_text("Descarga completada, pero no se pudo localizar el archivo");
                }
                if let Some(progress) = progress_for_finish.upgrade() {
                    progress.set_fraction(1.0);
                    progress.set_text(Some("Completada"));
                }
            }
            if let Some(cancel) = cancel_for_finish.upgrade() {
                cancel.set_sensitive(false);
            }
            if let Some(row) = row_for_finish.upgrade() {
                row.add_css_class("download-finished");
            }
            if let Some(list) = list_for_finish.upgrade() {
                trim_completed_rows(&list, 50);
            }

            let is_cancelled = cancelled_for_finish.get();
            let failure = failure_message_for_finish.borrow().clone();
            let (title, detail) = if is_cancelled {
                (
                    "Descarga cancelada".to_string(),
                    "La descarga se canceló.".to_string(),
                )
            } else if let Some(error) = failure {
                ("Descarga fallida".to_string(), error)
            } else {
                let destination = download.destination().and_then(|value| {
                    let path = PathBuf::from(value.as_str());
                    path.file_name()
                        .and_then(|name| name.to_str())
                        .map(|name| (name.to_string(), path.clone()))
                });
                if let Some((filename, path)) = destination {
                    let size = fs::metadata(&path)
                        .map(|metadata| metadata.len())
                        .unwrap_or_else(|_| download.received_data_length());
                    (
                        "Descarga lista".to_string(),
                        format!("{filename} — {}", format_size(size)),
                    )
                } else {
                    (
                        "Descarga completada".to_string(),
                        format!("{} bytes recibidos", download.received_data_length()),
                    )
                }
            };
            toast_title_for_finish.set_text(&title);
            toast_detail_for_finish.set_text(&detail);
            toast_popover_for_finish.popup();

            if active_for_finish.borrow().is_empty() {
                status_spinner_for_finish.stop();
                status_label_for_finish.set_text(if is_cancelled {
                    "Cancelada"
                } else if title == "Descarga fallida" {
                    "Error"
                } else {
                    "Listo"
                });
            } else {
                status_spinner_for_finish.start();
                status_label_for_finish.set_text("Descargando");
            }

            let generation = status_generation_for_finish.get().wrapping_add(1);
            status_generation_for_finish.set(generation);
            let generation_check = Rc::clone(&status_generation_for_finish);
            let button_weak = status_button_for_finish.downgrade();
            let spinner_weak = status_spinner_for_finish.downgrade();
            let toast_weak = toast_popover_for_finish.downgrade();
            let active_check = Rc::clone(&active_for_finish);
            gtk::glib::timeout_add_seconds_local(5, move || {
                if generation_check.get() == generation && active_check.borrow().is_empty() {
                    if let Some(button) = button_weak.upgrade() {
                        button.set_visible(false);
                    }
                    if let Some(spinner) = spinner_weak.upgrade() {
                        spinner.stop();
                    }
                    if let Some(toast) = toast_weak.upgrade() {
                        toast.popdown();
                    }
                }
                gtk::glib::ControlFlow::Break
            });
        });

        let download_for_cancel = download.clone();
        let cancelled_for_button = Rc::clone(&cancelled_by_user);
        let name_for_cancel = name.downgrade();
        cancel.connect_clicked(move |_| {
            cancelled_for_button.set(true);
            if let Some(name) = name_for_cancel.upgrade() {
                name.set_text("Cancelando…");
            }
            download_for_cancel.cancel();
        });
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temporary_history_path() -> PathBuf {
        std::env::temp_dir().join(format!(
            "caldris-download-history-{}-{}.json",
            std::process::id(),
            gtk::glib::uuid_string_random()
        ))
    }

    #[test]
    fn reads_only_regular_history_files() {
        let path = temporary_history_path();
        let records = vec![DownloadRecord {
            filename: "manual.pdf".to_string(),
            bytes: 123,
        }];
        std::fs::write(&path, serde_json::to_vec(&records).unwrap()).unwrap();

        assert_eq!(read_history_file(&path).unwrap(), records);
        std::fs::remove_file(path).unwrap();
    }

    #[test]
    fn rejects_oversized_history_files() {
        let path = temporary_history_path();
        std::fs::write(&path, vec![b' '; MAX_HISTORY_BYTES as usize + 1]).unwrap();

        assert!(read_history_file(&path).is_err());
        std::fs::remove_file(path).unwrap();
    }

    #[test]
    fn reserves_distinct_names_for_simultaneous_downloads() {
        let directory = std::env::temp_dir().join(format!(
            "caldris-download-reservations-{}-{}",
            std::process::id(),
            gtk::glib::uuid_string_random()
        ));
        std::fs::create_dir_all(&directory).unwrap();

        let mut reserved = HashSet::new();
        let first = available_destination_with_reservations(&directory, "report.pdf", &reserved);
        reserved.insert(first.clone());
        let second = available_destination_with_reservations(&directory, "report.pdf", &reserved);

        assert_ne!(first, second);
        assert_eq!(first.file_name().unwrap(), "report.pdf");
        assert_eq!(second.file_name().unwrap(), "report (1).pdf");

        std::fs::remove_dir(directory).unwrap();
    }

    #[cfg(unix)]
    #[test]
    fn avoids_dangling_symlinks_for_numbered_download_names() {
        use std::os::unix::fs::symlink;

        let directory = std::env::temp_dir().join(format!(
            "caldris-download-names-{}-{}",
            std::process::id(),
            gtk::glib::uuid_string_random()
        ));
        std::fs::create_dir_all(&directory).unwrap();
        let target = directory.join("missing-target");
        let base = directory.join("report.pdf");
        let occupied = directory.join("report (1).pdf");
        std::fs::write(&base, b"existing").unwrap();
        symlink(&target, &occupied).unwrap();

        let destination = available_destination(&directory, "report.pdf");
        assert_eq!(destination.file_name().unwrap(), "report (2).pdf");
        assert!(
            occupied
                .symlink_metadata()
                .unwrap()
                .file_type()
                .is_symlink()
        );

        std::fs::remove_file(occupied).unwrap();
        std::fs::remove_file(base).unwrap();
        std::fs::remove_dir(directory).unwrap();
    }

    #[cfg(unix)]
    #[test]
    fn rejects_history_symlinks_without_touching_the_target() {
        use std::os::unix::fs::symlink;

        let target = temporary_history_path();
        let link = temporary_history_path();
        std::fs::write(&target, b"[]").unwrap();
        symlink(&target, &link).unwrap();

        assert!(read_history_file(&link).is_err());
        assert_eq!(std::fs::read(&target).unwrap(), b"[]");

        std::fs::remove_file(link).unwrap();
        std::fs::remove_file(target).unwrap();
    }

    #[test]
    fn regular_download_check_accepts_files_and_rejects_directories() {
        let directory = std::env::temp_dir().join(format!(
            "caldris-download-entry-{}",
            gtk::glib::uuid_string_random()
        ));
        std::fs::create_dir_all(&directory).unwrap();
        let file = directory.join("manual.pdf");
        std::fs::write(&file, b"content").unwrap();

        assert!(is_regular_file(&file));
        assert!(!is_regular_file(&directory));

        std::fs::remove_dir_all(directory).unwrap();
    }

    #[cfg(unix)]
    #[test]
    fn regular_download_check_rejects_symlinks() {
        use std::os::unix::fs::symlink;

        let target = temporary_history_path();
        let link = temporary_history_path();
        std::fs::write(&target, b"content").unwrap();
        symlink(&target, &link).unwrap();

        assert!(!is_regular_file(&link));
        assert!(is_regular_file(&target));

        std::fs::remove_file(link).unwrap();
        std::fs::remove_file(target).unwrap();
    }

    #[test]
    fn download_history_serializes_only_filename_and_size() {
        let record = DownloadRecord {
            filename: "manual.pdf".to_string(),
            bytes: 4096,
        };
        let encoded = serde_json::to_string(&vec![record.clone()]).unwrap();
        assert!(encoded.contains("manual.pdf"));
        assert!(encoded.contains("4096"));
        assert!(!encoded.contains("https://"));
        let decoded: Vec<DownloadRecord> = serde_json::from_str(&encoded).unwrap();
        assert_eq!(decoded, vec![record]);
    }

    #[test]
    fn strips_path_components_and_forbidden_characters() {
        assert_eq!(safe_filename("../../bad:name?.txt"), "bad_name_.txt");
    }

    #[test]
    fn replaces_empty_and_dot_names() {
        assert_eq!(safe_filename(".."), "download");
        assert_eq!(safe_filename(""), "download");
    }

    #[test]
    fn removes_bidirectional_format_controls_from_names() {
        assert_eq!(safe_filename("photo\u{202e}gpj.exe"), "photo_gpj.exe");
    }

    #[test]
    fn keeps_sanitized_names_within_a_safe_component_length() {
        let name = safe_filename(&format!("{}.txt", "é".repeat(200)));
        assert!(name.len() <= 240);
        assert!(!name.is_empty());
    }

    #[cfg(unix)]
    #[test]
    fn avoids_dangling_symlink_names_when_selecting_download_destination() {
        use std::os::unix::fs::symlink;

        let directory = std::env::temp_dir().join(format!(
            "caldris-download-dangling-{}",
            gtk::glib::uuid_string_random()
        ));
        std::fs::create_dir_all(&directory).unwrap();
        let dangling_target = directory.join("missing-target");
        symlink(&dangling_target, directory.join("report.txt")).unwrap();

        let selected = available_destination(&directory, "report.txt");
        assert_eq!(
            selected.file_name().and_then(|name| name.to_str()),
            Some("report (1).txt")
        );

        std::fs::remove_dir_all(directory).unwrap();
    }

    #[test]
    fn download_destination_is_canonical_and_absolute() {
        let directory = std::env::temp_dir().join(format!(
            "caldris-download-absolute-{}",
            gtk::glib::uuid_string_random()
        ));
        std::fs::create_dir_all(&directory).unwrap();

        let selected = absolute_download_destination(&directory, "manual.pdf").unwrap();
        assert!(selected.is_absolute());
        assert_eq!(
            selected.file_name().and_then(|name| name.to_str()),
            Some("manual.pdf")
        );

        std::fs::remove_dir_all(directory).unwrap();
    }

    #[test]
    fn chooses_a_non_existing_name_without_overwrite() {
        let directory = std::env::temp_dir().join(format!(
            "caldris-download-test-{}",
            gtk::glib::uuid_string_random()
        ));
        std::fs::create_dir_all(&directory).unwrap();
        std::fs::write(directory.join("report.txt"), b"existing").unwrap();

        let selected = available_destination(&directory, "report.txt");
        assert_eq!(
            selected.file_name().and_then(|name| name.to_str()),
            Some("report (1).txt")
        );

        std::fs::remove_dir_all(directory).unwrap();
    }
}
