use thiserror::Error;

#[derive(Error, Debug)]
pub enum FileError {
    #[error("IO Error.")]
    IO(#[from] std::io::Error),

    #[error("TOML Serialization Error.")]
    TomlSerialization(#[from] toml::ser::Error),

    #[error("TOML Deserialization Error.")]
    TomlDeserialization(#[from] toml::de::Error),
}

impl FileError {
    #[allow(
        clippy::unnecessary_wraps,
        reason = "Same signature as other error types"
    )]
    pub fn additional_info(&self) -> Option<String> {
        match self {
            Self::IO(err) => Some(err.to_string()),
            Self::TomlSerialization(err) => Some(err.to_string()),
            Self::TomlDeserialization(err) => Some(err.to_string()),
        }
    }
}

/// Logs a fatal error, prints it to stderr (the log file isn't visible in a terminal) and exits.
pub fn fatal(message: &str) -> ! {
    log::error!("{message}");
    eprintln!("{message}");
    std::process::exit(1);
}
