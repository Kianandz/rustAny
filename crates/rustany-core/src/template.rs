use std::fs;
use std::path::{Path, PathBuf};
use crate::config::{ProjectKind, ProjectMetadata, RustAnyConfig};
use crate::error::{Result, RustAnyError};

pub struct TemplateEngine;

impl TemplateEngine {
    /// Generates scaffolding in `target_dir` according to `config.project_kind`
    pub fn generate_scaffolding<P: AsRef<Path>>(
        config: &RustAnyConfig,
        target_dir: P,
    ) -> Result<()> {
        let target_dir = target_dir.as_ref();
        if !target_dir.exists() {
            fs::create_dir_all(target_dir)?;
        }

        match config.project_kind {
            ProjectKind::Web => Self::scaffold_web_wrapper(config, target_dir),
            ProjectKind::RustApp => Self::scaffold_pure_rust(config, target_dir),
            ProjectKind::PythonScript => Self::scaffold_python_wrapper(config, target_dir),
            _ => Self::scaffold_custom(config, target_dir),
        }
    }

    fn scaffold_web_wrapper(config: &RustAnyConfig, target_dir: &Path) -> Result<()> {
        let src_dir = target_dir.join("src");
        let static_dir = target_dir.join("static");
        fs::create_dir_all(&src_dir)?;
        fs::create_dir_all(&static_dir)?;

        // Generate Cargo.toml
        let cargo_toml = format!(
            r#"[package]
name = "{}"
version = "{}"
edition = "2021"
description = "{}"

[dependencies]
wry = "0.35"
tao = "0.28"
"#,
            config.metadata.name,
            config.metadata.version,
            config.metadata.description
        );
        fs::write(target_dir.join("Cargo.toml"), cargo_toml)?;

        // Generate main.rs (Native WebView wrapper using wry)
        let main_rs = format!(
            r#"use wry::{{
    application::{{
        event::{{Event, StartCause, WindowEvent}},
        event_loop::{{ControlFlow, EventLoop}},
        window::WindowBuilder,
    }},
    webview::WebViewBuilder,
}};

fn main() -> wry::Result<()> {{
    let event_loop = EventLoop::new();
    let window = WindowBuilder::new()
        .with_title("{}")
        .build(&event_loop)?;

    let _webview = WebViewBuilder::new(window)?
        .with_html(include_str!("../static/index.html"))?
        .build()?;

    event_loop.run(move |event, _, control_flow| {{
        *control_flow = ControlFlow::Wait;
        match event {{
            Event::NewEvents(StartCause::Init) => println!("rustAny App Initialized!"),
            Event::WindowEvent {{
                event: WindowEvent::CloseRequested,
                ..
            }} => *control_flow = ControlFlow::Exit,
            _ => (),
        }}
    }});
}}
"#,
            config.metadata.name
        );
        fs::write(src_dir.join("main.rs"), main_rs)?;

        // Create sample index.html if not already existing
        let index_html_path = static_dir.join("index.html");
        if !index_html_path.exists() {
            let html_content = format!(
                r#"<!DOCTYPE html>
<html>
<head>
    <meta charset="utf-8">
    <title>{}</title>
    <style>
        body {{ font-family: system-ui, sans-serif; display: flex; justify-content: center; align-items: center; height: 100vh; margin: 0; background: #121212; color: #fff; }}
        .card {{ background: #1e1e1e; padding: 2rem; border-radius: 12px; box-shadow: 0 4px 12px rgba(0,0,0,0.5); text-align: center; }}
        h1 {{ margin-top: 0; color: #ff8000; }}
    </style>
</head>
<body>
    <div class="card">
        <h1>{}</h1>
        <p>Crafted natively with <b>rustAny</b></p>
    </div>
</body>
</html>"#,
                config.metadata.name, config.metadata.name
            );
            fs::write(index_html_path, html_content)?;
        }

        Ok(())
    }

    fn scaffold_pure_rust(config: &RustAnyConfig, target_dir: &Path) -> Result<()> {
        let src_dir = target_dir.join("src");
        fs::create_dir_all(&src_dir)?;

        let cargo_toml = format!(
            r#"[package]
name = "{}"
version = "{}"
edition = "2021"
description = "{}"

[dependencies]
"#,
            config.metadata.name,
            config.metadata.version,
            config.metadata.description
        );
        fs::write(target_dir.join("Cargo.toml"), cargo_toml)?;

        let main_rs = format!(
            r#"fn main() {{
    println!("Hello from {}! Crafted natively via rustAny.");
}}
"#,
            config.metadata.name
        );
        fs::write(src_dir.join("main.rs"), main_rs)?;

        Ok(())
    }

    fn scaffold_python_wrapper(config: &RustAnyConfig, target_dir: &Path) -> Result<()> {
        let src_dir = target_dir.join("src");
        fs::create_dir_all(&src_dir)?;

        let cargo_toml = format!(
            r#"[package]
name = "{}"
version = "{}"
edition = "2021"

[dependencies]
pyo3 = {{ version = "0.20", features = ["auto-initialize"] }}
"#,
            config.metadata.name, config.metadata.version
        );
        fs::write(target_dir.join("Cargo.toml"), cargo_toml)?;

        let main_rs = r#"use pyo3::prelude::*;

fn main() -> PyResult<()> {
    pyo3::prepare_freethreaded_python();
    Python::with_gil(|py| {
        let sys = py.import("sys")?;
        let version: String = sys.getattr("version")?.extract()?;
        println!("Embedded Python initialized via rustAny: {}", version);
        Ok(())
    })
}
"#;
        fs::write(src_dir.join("main.rs"), main_rs)?;

        Ok(())
    }

    fn scaffold_custom(config: &RustAnyConfig, target_dir: &Path) -> Result<()> {
        Self::scaffold_pure_rust(config, target_dir)
    }
}
