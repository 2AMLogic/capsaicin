//! Source text management: files, byte offsets and line/column lookup.
//!
//! Every token carries a [`Span`], a half-open range of byte offsets into one
//! file held by a [`SourceMap`]. The map resolves a span to a 1-based line and
//! column, which is what a [`Diagnostic`](crate::Diagnostic) prints. A token
//! keeps the span of the text it was written at, so a token that macro
//! expansion copies out of a definition still points into that definition.

/// Identifies one file inside a [`SourceMap`].
pub type FileId = u32;

/// A half-open byte range `start..end` into the text of one source file.
///
/// Offsets are `u32`; a file larger than 4 GiB is rejected before it is lexed
/// (see [`Limits`](crate::Limits::max_file_bytes)).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Span {
    pub file: FileId,
    pub start: u32,
    pub end: u32,
}

impl Span {
    pub fn new(file: FileId, start: usize, end: usize) -> Self {
        Self {
            file,
            start: start as u32,
            end: end as u32,
        }
    }
}

/// A file, its text and an index of where each line starts.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SourceFile {
    pub id: FileId,
    /// Path as given to the preprocessor, or a placeholder such as `<string>`.
    pub path: String,
    pub text: String,
    line_starts: Vec<usize>,
}

impl SourceFile {
    pub fn new(id: FileId, path: impl Into<String>, text: String) -> Self {
        let line_starts = std::iter::once(0)
            .chain(
                text.bytes()
                    .enumerate()
                    .filter_map(|(i, b)| (b == b'\n').then_some(i + 1)),
            )
            .collect();
        Self {
            id,
            path: path.into(),
            text,
            line_starts,
        }
    }

    /// Converts a byte offset to a 1-based `(line, column)`.
    ///
    /// The column counts characters, not bytes, so it matches what an editor
    /// shows for non-ASCII text.
    pub fn line_col(&self, offset: usize) -> (usize, usize) {
        let offset = offset.min(self.text.len());
        let line = match self.line_starts.binary_search(&offset) {
            Ok(i) => i,
            Err(i) => i - 1,
        };
        let col = self.text[self.line_starts[line]..offset].chars().count() + 1;
        (line + 1, col)
    }

    /// Resolves a byte offset to the path, line and column of this file.
    pub fn location(&self, offset: usize) -> Location {
        let (line, column) = self.line_col(offset);
        Location {
            path: self.path.clone(),
            line,
            column,
        }
    }
}

/// All files that took part in one run.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SourceMap {
    files: Vec<SourceFile>,
}

impl SourceMap {
    pub fn new() -> Self {
        Self::default()
    }

    /// Adds a file and returns its id.
    pub fn add(&mut self, path: impl Into<String>, text: String) -> FileId {
        let id = self.files.len() as FileId;
        self.files.push(SourceFile::new(id, path, text));
        id
    }

    pub fn file(&self, id: FileId) -> &SourceFile {
        &self.files[id as usize]
    }

    pub fn files(&self) -> &[SourceFile] {
        &self.files
    }

    /// The text a span covers, or the empty string for a span outside its file.
    pub fn text(&self, span: Span) -> &str {
        self.files[span.file as usize]
            .text
            .get(span.start as usize..span.end as usize)
            .unwrap_or("")
    }

    /// Resolves a span to the path, 1-based line and 1-based column of its start.
    pub fn location(&self, span: Span) -> Location {
        self.file(span.file).location(span.start as usize)
    }
}

/// A resolved position in a source file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Location {
    pub path: String,
    pub line: usize,
    pub column: usize,
}

impl std::fmt::Display for Location {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}:{}:{}", self.path, self.line, self.column)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn line_col_is_one_based_and_counts_characters() {
        let f = SourceFile::new(0, "a.va", "ab\ncdé\nf\n".to_string());
        assert_eq!(f.line_col(0), (1, 1));
        assert_eq!(f.line_col(2), (1, 3));
        assert_eq!(f.line_col(3), (2, 1));
        assert_eq!(f.line_col(7), (2, 4));
        assert_eq!(f.line_col(9), (3, 2));
        assert_eq!(f.line_col(100), (4, 1));
    }

    #[test]
    fn a_span_resolves_to_text_and_location() {
        let mut m = SourceMap::new();
        m.add("x.va", "`define N 4\n".to_string());
        m.add("y.va", "n".to_string());
        let span = Span::new(0, 10, 11);
        assert_eq!(m.text(span), "4");
        let loc = m.location(span);
        assert_eq!((loc.path.as_str(), loc.line, loc.column), ("x.va", 1, 11));
        assert_eq!(loc.to_string(), "x.va:1:11");
        assert_eq!(m.files().len(), 2);
        assert_eq!(m.file(1).text, "n");
        assert_eq!(m.text(Span::new(0, 10, 99)), "");
    }
}
