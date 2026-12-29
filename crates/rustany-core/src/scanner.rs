use std::collections::HashMap;
use std::path::{Path, PathBuf};
use walkdir::WalkDir;
use crate::config::ProjectKind;
use crate::error::{Result, RustAnyError};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FileCategory {
    Html,
    Css,
    JavaScript,
    TypeScript,
    RustSource,
    PythonSource,
    Image,
    Audio,
    Config,
    Archive,
    Binary,
    Other,
}

#[derive(Debug, Clone)]
pub struct ScannedFile {
    pub relative_path: PathBuf,
    pub absolute_path: PathBuf,
    pub category: FileCategory,
    pub size_bytes: u64,
    pub extension: Option<String>,
}

#[derive(Debug, Clone)]
pub struct ScanSummary {
    pub root_path: PathBuf,
    pub files: Vec<ScannedFile>,
    pub file_count_by_cat: HashMap<String, usize>,
    pub total_size_bytes: u64,
    pub detected_kind: ProjectKind,
    pub main_entry_file: Option<PathBuf>,
}

pub struct Scanner;

impl Scanner {

    pub fn scan_path<P: AsRef<Path>>(root: P) -> Result<ScanSummary> {
        let root = root.as_ref();
        if !root.exists() {
            return Err(RustAnyError::NotFound(root.to_path_buf()));
        }

        let mut scanned_files = Vec::new();
        let mut total_size = 0u64;
        let mut cat_counts: HashMap<String, usize> = HashMap::new();

        if root.is_file() {
            let cat = Self::categorize_file(root);
            let metadata = std::fs::metadata(root)?;
            let size = metadata.len();
            let ext = root.extension().and_then(|e| e.to_str()).map(|s| s.to_lowercase());

            let scanned = ScannedFile {
                relative_path: root.file_name().map(PathBuf::from).unwrap_or_else(|| PathBuf::from("file")),
                absolute_path: root.to_path_buf(),
                category: cat.clone(),
                size_bytes: size,
                extension: ext,
            };
            let cat_name = format!("{:?}", cat);
            *cat_counts.entry(cat_name).or_insert(0) += 1;
            total_size += size;
            scanned_files.push(scanned);

            let detected = Self::detect_kind(&scanned_files);
            let main_entry = Some(root.to_path_buf());

            return Ok(ScanSummary {
                root_path: root.to_path_buf(),
                files: scanned_files,
                file_count_by_cat: cat_counts,
                total_size_bytes: total_size,
                detected_kind: detected,
                main_entry_file: main_entry,
            });
        }

        for entry in WalkDir::new(root).into_iter().filter_map(|e| e.ok()) {
            if entry.file_type().is_file() {
                let abs_path = entry.path().to_path_buf();
                let rel_path = abs_path.strip_prefix(root).unwrap_or(&abs_path).to_path_buf();

                if rel_path.components().any(|c| c.as_os_str().to_string_lossy().starts_with('.')) {
                    continue;
                }

                let cat = Self::categorize_file(&abs_path);
                let metadata = entry.metadata().map_err(RustAnyError::from)?;
                let size = metadata.len();
                let ext = abs_path.extension().and_then(|e| e.to_str()).map(|s| s.to_lowercase());

                let cat_name = format!("{:?}", cat);
                *cat_counts.entry(cat_name).or_insert(0) += 1;
                total_size += size;

                scanned_files.push(ScannedFile {
                    relative_path: rel_path,
                    absolute_path: abs_path,
                    category: cat,
                    size_bytes: size,
                    extension: ext,
                });
            }
        }

        let detected = Self::detect_kind(&scanned_files);
        let main_entry = Self::find_main_entry(&scanned_files, &detected);

        Ok(ScanSummary {
            root_path: root.to_path_buf(),
            files: scanned_files,
            file_count_by_cat: cat_counts,
            total_size_bytes: total_size,
            detected_kind: detected,
            main_entry_file: main_entry,
        })
    }

    pub fn categorize_file(path: &Path) -> FileCategory {
        match path.extension().and_then(|e| e.to_str()).map(|s| s.to_lowercase()).as_deref() {
            Some("html") | Some("htm") => FileCategory::Html,
            Some("css") | Some("scss") | Some("sass") | Some("less") => FileCategory::Css,
            Some("js") | Some("mjs") | Some("cjs") | Some("jsx") => FileCategory::JavaScript,
            Some("ts") | Some("tsx") => FileCategory::TypeScript,
            Some("rs") => FileCategory::RustSource,
            Some("py") | Some("pyw") => FileCategory::PythonSource,
            Some("png") | Some("jpg") | Some("jpeg") | Some("gif") | Some("svg") | Some("webp") | Some("ico") => FileCategory::Image,
            Some("mp3") | Some("wav") | Some("ogg") | Some("flac") => FileCategory::Audio,
            Some("json") | Some("toml") | Some("yaml") | Some("yml") | Some("ini") | Some("xml") => FileCategory::Config,
            Some("zip") | Some("tar") | Some("gz") | Some("xz") | Some("7z") => FileCategory::Archive,
            Some("exe") | Some("dll") | Some("so") | Some("dylib") | Some("wasm") => FileCategory::Binary,
            _ => FileCategory::Other,
        }
    }

    fn detect_kind(files: &[ScannedFile]) -> ProjectKind {
        let has_cargo = files.iter().any(|f| f.relative_path.file_name().map(|n| n.to_string_lossy()) == Some("Cargo.toml".into()));
        let rust_count = files.iter().filter(|f| f.category == FileCategory::RustSource).count();
        if has_cargo || rust_count > 0 {
            return ProjectKind::RustApp;
        }

        let has_index_html = files.iter().any(|f| f.relative_path.file_name().map(|n| n.to_string_lossy().to_lowercase()) == Some("index.html".to_string()));
        let web_count = files.iter().filter(|f| matches!(f.category, FileCategory::Html | FileCategory::Css | FileCategory::JavaScript | FileCategory::TypeScript)).count();
        if has_index_html || web_count > 0 {
            return ProjectKind::Web;
        }

        let has_package = files.iter().any(|f| f.relative_path.file_name().map(|n| n.to_string_lossy()) == Some("package.json".into()));
        if has_package {
            return ProjectKind::NodeJsApp;
        }

        let py_count = files.iter().filter(|f| f.category == FileCategory::PythonSource).count();
        if py_count > 0 {
            return ProjectKind::PythonScript;
        }

        if !files.is_empty() && files.iter().all(|f| matches!(f.category, FileCategory::Image | FileCategory::Audio | FileCategory::Other)) {
            return ProjectKind::StaticAssets;
        }

        ProjectKind::Custom
    }

    fn find_main_entry(files: &[ScannedFile], kind: &ProjectKind) -> Option<PathBuf> {
        match kind {
            ProjectKind::Web => files.iter().find(|f| f.relative_path.file_name().map(|n| n.to_string_lossy().to_lowercase()) == Some("index.html".to_string())).map(|f| f.relative_path.clone()),
            ProjectKind::RustApp => files.iter().find(|f| f.relative_path.ends_with("main.rs")).or_else(|| files.iter().find(|f| f.relative_path.ends_with("lib.rs"))).map(|f| f.relative_path.clone()),
            ProjectKind::PythonScript => files.iter().find(|f| f.relative_path.ends_with("main.py")).or_else(|| files.iter().find(|f| f.relative_path.ends_with("app.py"))).map(|f| f.relative_path.clone()),
            _ => files.first().map(|f| f.relative_path.clone()),
        }
    }
}

