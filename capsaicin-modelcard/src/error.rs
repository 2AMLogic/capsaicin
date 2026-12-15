//! Error type for the model-card reader.

use std::fmt;
use std::path::Path;
use std::sync::Arc;

/// Where in a library file an error was found.
///
/// `line` is the 1-based number of the first physical line of the
/// statement; `column` is the 1-based offset into the statement text after
/// continuation lines have been joined.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Location {
    pub file: Arc<Path>,
    pub line: usize,
    pub column: usize,
}

impl Location {
    pub(crate) fn new(file: &Arc<Path>, line: usize, column: usize) -> Self {
        Self {
            file: Arc::clone(file),
            line,
            column,
        }
    }

    /// The location of the library itself, which was written nowhere.
    pub(crate) fn nowhere() -> Self {
        Self {
            file: Arc::from(Path::new("")),
            line: 0,
            column: 0,
        }
    }

    /// Whether this is the library's own, unwritten location.
    pub(crate) fn is_nowhere(&self) -> bool {
        self.line == 0
    }
}

impl Default for Location {
    fn default() -> Self {
        Self::nowhere()
    }
}

impl fmt::Display for Location {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.is_nowhere() {
            return f.write_str("the library");
        }
        write!(f, "{}:{}:{}", self.file.display(), self.line, self.column)
    }
}

/// An error from reading a library or resolving an instance.
#[derive(Clone, Debug)]
pub struct Error {
    message: String,
    location: Option<Location>,
    source: Option<Arc<std::io::Error>>,
}

impl Error {
    pub(crate) fn new(message: impl Into<String>) -> Self {
        Self {
            message: message.into(),
            location: None,
            source: None,
        }
    }

    pub(crate) fn at(mut self, location: Location) -> Self {
        if self.location.is_none() {
            self.location = Some(location);
        }
        self
    }

    /// Uses `location` when the error has none of its own, as for a file
    /// that fails to load: the statement that referenced it is where the
    /// reader can point.
    pub(crate) fn with_fallback(self, location: Location) -> Self {
        if self.location.is_some() {
            return self;
        }
        self.at(location)
    }

    pub(crate) fn io(error: std::io::Error, path: &Path) -> Self {
        Self {
            message: format!("cannot read {}", path.display()),
            location: None,
            source: Some(Arc::new(error)),
        }
    }

    /// The message, without its location.
    pub fn message(&self) -> &str {
        &self.message
    }

    /// The file, line and column the error refers to, when known.
    pub fn location(&self) -> Option<&Location> {
        self.location.as_ref()
    }
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match &self.location {
            Some(loc) => write!(f, "{loc}: {}", self.message),
            None => f.write_str(&self.message),
        }
    }
}

impl std::error::Error for Error {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        self.source
            .as_ref()
            .map(|e| e as &(dyn std::error::Error + 'static))
    }
}
