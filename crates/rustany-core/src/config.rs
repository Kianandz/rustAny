use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use crate::error::{Result, RustAnyError};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub enum ProjectKind {
    Web,           // HTML/CSS/JS frontend
    RustApp,       // Pure Rust app (main.rs, Cargo.toml)
    PythonScript,  // Python based app
    NodeJsApp,     // Node/JavaScript backend/fullstack
    StaticAssets,  // Images, documents, icons only
    Custom,        // Mixed or user-defined
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum TargetPlatform {
    WindowsExe,
    LinuxDeb,
    LinuxAppImage,
    LinuxArch,
    AndroidApk,
    WebBundle,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProjectMetadata {
    pub name: String,
    pub version: String,
    pub description: String,
    pub authors: Vec<String>,
    pub license: String,
    pub identifier: String, // e.g. "com.example.myapp"
    pub icon_path: Option<PathBuf>,
}

impl Default for ProjectMetadata {
    fn default() -> Self {
        Self {
            name: "rustany-app".to_string(),
            version: "0.1.0".to_string(),
            description: "Native app built with rustAny".to_string(),
            authors: vec![],
            license: "MIT".to_string(),
            identifier: "com.rustany.app".to_string(),
            icon_path: None,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BuildSettings {
    pub release: bool,
    pub strip_binaries: bool,
    pub custom_cargo_flags: Vec<String>,
    pub environment_vars: HashMap<String, String>,
    pub injection_code_pre: Option<String>,
    pub injection_code_post: Option<String>,
}

impl Default for BuildSettings {
    fn default() -> Self {
        Self {
            release: true,
            strip_binaries: true,
            custom_cargo_flags: vec![],
            environment_vars: HashMap::new(),
            injection_code_pre: None,
            injection_code_post: None,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RustAnyConfig {
    pub project_kind: ProjectKind,
    pub metadata: ProjectMetadata,
    pub targets: Vec<TargetPlatform>,
    pub output_dir: PathBuf,
    pub settings: BuildSettings,
}

impl Default for RustAnyConfig {
    fn default() -> Self {
        Self {
            project_kind: ProjectKind::Custom,
            metadata: ProjectMetadata::default(),
            targets: vec![TargetPlatform::WindowsExe],
            output_dir: PathBuf::from("dist"),
            settings: BuildSettings::default(),
        }
    }
}

impl RustAnyConfig {
    pub fn to_toml_string(&self) -> Result<String> {
        toml::to_string_pretty(self).map_err(|e| RustAnyError::Serialization(e.to_string()))
    }

    pub fn from_toml_str(content: &str) -> Result<Self> {
        toml::from_str(content).map_err(|e| RustAnyError::InvalidConfig(e.to_string()))
    }

    pub fn to_json_string(&self) -> Result<String> {
        serde_json::to_string_pretty(self).map_err(|e| RustAnyError::Serialization(e.to_string()))
    }

    pub fn from_json_str(content: &str) -> Result<Self> {
        serde_json::from_str(content).map_err(|e| RustAnyError::InvalidConfig(e.to_string()))
    }

    pub fn save_to_file<P: AsRef<Path>>(&self, path: P) -> Result<()> {
        let path = path.as_ref();
        let content = if path.extension().and_then(|s| s.to_str()) == Some("json") {
            self.to_json_string()?
        } else {
            self.to_toml_string()?
        };
        std::fs::write(path, content)?;
        Ok(())
    }

    pub fn load_from_file<P: AsRef<Path>>(path: P) -> Result<Self> {
        let path = path.as_ref();
        if !path.exists() {
            return Err(RustAnyError::NotFound(path.to_path_buf()));
        }
        let content = std::fs::read_to_string(path)?;
        if path.extension().and_then(|s| s.to_str()) == Some("json") {
            Self::from_json_str(&content)
        } else {
            Self::from_toml_str(&content)
        }
    }
}
