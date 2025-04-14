// SPDX-FileCopyrightText: 2025  Chris Heywood
// SPDX-License-Identifier: GPL-3.0-or-later

use chrono::Local;
use gtk::{gio, glib};
use std::fs::{create_dir_all, metadata, read_dir, remove_file, DirEntry, File};
use std::io::Write;
use std::path::PathBuf;

/// Save `contents` to new file, retaining `limit` number of saves
pub fn save(limit: i32, contents: String) {
    if !init_export_dir() {
        return;
    }
    if let Some(filename) = unique_filename() {
        save_to_path(filename, contents);
        trim_saves(limit);
    }
}

/// Open file manager to directory containing the saves
pub fn show_directory() {
    let dir = directory();
    if dir.exists() {
        let dir_str = dir.to_str().expect("Failed to get directory as string");
        let uri = format!("file://{dir_str}");
        if let Err(error) =
            gio::AppInfo::launch_default_for_uri(uri.as_str(), gio::AppLaunchContext::NONE)
        {
            log::error!("Failed to open emergency saves directory '{uri}': {error}");
        }
    }
}

fn init_export_dir() -> bool {
    let path = directory();
    if !path.exists() {
        if let Err(e) = create_dir_all(&path) {
            log::error!(
                "Failed to create directory '{}': {e}",
                path.to_str().unwrap_or("unknown")
            );
            return false;
        }
    }
    true
}

fn directory() -> PathBuf {
    glib::user_data_dir().join("buffer").join("recovery")
}

fn unique_filename() -> Option<PathBuf> {
    let mut attempts = 0;
    let mut success = false;
    let mut location: PathBuf = PathBuf::default();
    let dir = directory();

    let date = Local::now();

    while attempts < 100 {
        location = dir
            .clone()
            .join(date.format("%Y-%m-%dT%H%M%S.%f.txt").to_string());
        if !location.exists() {
            success = true;
            break;
        }
        attempts += 1;
    }
    if success {
        Some(location)
    } else {
        None
    }
}

fn save_to_path(path: PathBuf, contents: String) {
    let mut file = File::create(&path).expect("Failed to create file");
    file.write_all(contents.as_bytes())
        .expect("Failed to write file");
    log::info!("Saved to {}", path.to_str().unwrap());
}

fn trim_saves(limit: i32) {
    let dir = directory();
    let paths = read_dir(dir).unwrap();
    let limit = limit as usize;

    let mut txt_files: Vec<DirEntry> = paths
        .into_iter()
        .filter_map(|path| {
            let entry = path.unwrap();
            let entry_path = entry.path();
            if let Some(extension) = entry_path.extension() {
                if extension == "txt" {
                    return Some(entry);
                }
            }
            None
        })
        .collect();

    if txt_files.len() <= limit {
        return;
    }

    txt_files.sort_by_key(|entry| {
        let path = entry.path();
        let metadata = metadata(&path);
        if metadata.is_err() {
            return 0_u64;
        }

        let last_modified = metadata.unwrap().modified();
        if last_modified.is_err() {
            return 0_u64;
        }
        let elapsed = last_modified.unwrap().elapsed();
        if elapsed.is_err() {
            return 0_u64;
        }
        elapsed.unwrap().as_secs()
    });
    for entry in txt_files[limit..].iter() {
        let path = entry.path();
        let log_path = path.to_str().unwrap_or("Unknown?");
        log::debug!("Trimming {log_path}");
        if let Err(error) = remove_file(&path) {
            log::warn!("Failed to remove {log_path} for emergency recovery trimming: {error}");
        }
    }
}
