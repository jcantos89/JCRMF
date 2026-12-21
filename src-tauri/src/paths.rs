//! Caminhos da aplicação. Sempre via `directories::ProjectDirs` —
//! nada de `/home` ou `C:\Users` fixos.
//!
//! Linux:   ~/.local/share/lawcrm/
//! Windows: %APPDATA%\seuescritorio\LawCRM\data\
//! macOS:   ~/Library/Application Support/br.com.seuescritorio.LawCRM/

use std::path::PathBuf;

use directories::ProjectDirs;

use crate::error::{AppError, AppResult};

#[derive(Debug, Clone)]
pub struct AppPaths {
    pub data_dir: PathBuf,
    pub db_file: PathBuf,
    pub logs_dir: PathBuf,
    pub backups_dir: PathBuf,
}

impl AppPaths {
    pub fn resolve() -> AppResult<Self> {
        let dirs =
            ProjectDirs::from("br.com", "seuescritorio", "LawCRM").ok_or(AppError::NoDataDir)?;
        Ok(Self::from_root(dirs.data_dir().to_path_buf()))
    }

    pub fn from_root(data_dir: PathBuf) -> Self {
        Self {
            db_file: data_dir.join("lawcrm.sqlite3"),
            logs_dir: data_dir.join("logs"),
            backups_dir: data_dir.join("backups"),
            data_dir,
        }
    }

    pub fn ensure(&self) -> AppResult<()> {
        for d in [&self.data_dir, &self.logs_dir, &self.backups_dir] {
            std::fs::create_dir_all(d)?;
        }
        Ok(())
    }
}
