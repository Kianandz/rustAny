use tokio::process::Command;
use rustany_core::{RustAnyConfig, TargetPlatform, Result, RustAnyError};

pub struct Builder;

impl Builder {
    pub async fn build(config: &RustAnyConfig, target: TargetPlatform) -> Result<()> {
        match target {
            TargetPlatform::WindowsExe => Self::build_windows(config).await,
            TargetPlatform::WebBundle => Self::build_web(config).await,
            _ => Err(RustAnyError::Build("Target belum diimplementasikan".into())),
        }
    }

    async fn build_windows(config: &RustAnyConfig) -> Result<()> {
        let mut cmd = Command::new("cargo");
        cmd.args(["build", "--release"]);
        
        let status = cmd.status().await.map_err(|e| RustAnyError::Build(e.to_string()))?;
        if !status.success() {
            return Err(RustAnyError::Build("Cargo build failed".into()));
        }
        Ok(())
    }

    async fn build_web(_config: &RustAnyConfig) -> Result<()> {
        Ok(())
    }
}
