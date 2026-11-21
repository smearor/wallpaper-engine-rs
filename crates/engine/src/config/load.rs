use crate::EngineError;
use crate::config::Config;
use crate::config::ConfigFile;
use std::path::Path;
use std::path::PathBuf;

/// The config file name inside the config directory.
pub const CONFIG_FILE_NAME: &str = "config.toml";

impl ConfigFile {
    /// Parses a TOML document into the raw config shape.
    pub fn from_toml_str(document: &str) -> Result<Self, EngineError> {
        Ok(toml::from_str(document)?)
    }

    /// Loads `config.toml` from a file path.
    pub fn load(path: impl AsRef<Path>) -> Result<Self, EngineError> {
        let document = std::fs::read_to_string(path.as_ref())?;
        Self::from_toml_str(&document)
    }
}

impl Config {
    /// Loads, parses and validates `path`.
    pub fn load(path: impl AsRef<Path>) -> Result<Self, EngineError> {
        let path = path.as_ref();
        ConfigFile::load(path)?.into_config(Some(path.to_path_buf()))
    }

    /// Loads, parses and validates `dir/config.toml`.
    pub fn load_dir(dir: impl AsRef<Path>) -> Result<Self, EngineError> {
        Self::load(dir.as_ref().join(CONFIG_FILE_NAME))
    }

    /// Writes this config to `path` atomically (tmp file + rename)
    /// and records `path` as the new source path.
    pub fn save(&mut self, path: impl AsRef<Path>) -> Result<(), EngineError> {
        let path = path.as_ref();
        let document = toml::to_string_pretty(&self.to_file())?;
        let tmp_path: PathBuf = path.with_extension("toml.tmp");
        std::fs::write(&tmp_path, document)?;
        std::fs::rename(&tmp_path, path)?;
        self.source_path = Some(path.to_path_buf());
        Ok(())
    }
}
