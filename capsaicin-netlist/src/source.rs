//! Source text management: files, byte offsets and line/column lookup.
//!
//! Every token, expression node and error carries a [`Span`], a half-open
//! range of byte offsets into one file held by a [`SourceMap`]. The map
//! resolves a span to a 1-based line and column, which is what an
//! [`Error`](crate::Error) prints.

/// Identifies one file inside a [`SourceMap`].
pub type FileId = u32;

/// A half-open byte range `start..end` into the text of one source file.
///
/// Offsets are `u32`; a file larger than 4 GiB is rejected before it is
/// lexed (see [`crate::ParseOptions::max_file_bytes`]).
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

    /// The smallest span that covers both `self` and `other`.
    pub fn to(self, other: Span) -> Span {
        Span {
            file: self.file,
            start: self.start.min(other.start),
            end: self.end.max(other.end),
        }
    }
}

/// A file, its text and an index of where each line starts.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SourceFile {
    pub id: FileId,
    /// Path as given to the parser, or a placeholder such as `<string>`.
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

    /// The raw text of the first physical line, without its newline.
    pub fn first_line(&self) -> &str {
        let end = self.text.find('\n').unwrap_or(self.text.len());
        self.text[..end].trim_end_matches('\r')
    }

    /// Byte offset just past the first line's newline, or the text length.
    pub fn after_first_line(&self) -> usize {
        match self.text.find('\n') {
            Some(i) => i + 1,
            None => self.text.len(),
        }
    }

    /// Converts a byte offset to a 1-based `(line, column)`.
    ///
    /// The column counts characters, not bytes, so it matches what an editor
    /// shows for non-ASCII text.
    pub fn line_col(&self, offset: usize) -> (usize, usize) {
        let mut offset = offset.min(self.text.len());
        // An offset inside a multibyte character reports that character.
        while !self.text.is_char_boundary(offset) {
            offset -= 1;
        }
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

/// All files that took part in one parse.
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

    /// Resolves a span to the path, 1-based line and 1-based column of its start.
    pub fn location(&self, span: Span) -> Location {
        self.file(span.file).location(span.start as usize)
    }

    /// Builds an error located at `span`.
    pub fn error(
        &self,
        kind: crate::ErrorKind,
        span: Span,
        message: impl Into<String>,
    ) -> crate::Error {
        crate::Error::new(kind, span, self.file(span.file), message)
    }
}

/// A resolved position in a source file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Location {
    pub path: String,
    pub line: usize,
    pub column: usize,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn line_col_is_one_based_and_counts_characters() {
        let f = SourceFile::new(0, "a.sp", "ab\ncdé\nf\n".to_string());
        assert_eq!(f.line_col(0), (1, 1));
        assert_eq!(f.line_col(2), (1, 3));
        assert_eq!(f.line_col(3), (2, 1));
        assert_eq!(f.line_col(7), (2, 4));
        assert_eq!(f.line_col(9), (3, 2));
        assert_eq!(f.line_col(100), (4, 1));
    }

    #[test]
    fn line_col_inside_a_multibyte_character_does_not_panic() {
        // 'é' occupies bytes 5..7 of line 2; offset 6 is mid-character.
        let f = SourceFile::new(0, "a.sp", "ab\ncdé\nf\n".to_string());
        assert_eq!(f.line_col(6), (2, 3));
        let g = SourceFile::new(0, "b.sp", "\u{20ac}x\n".to_string());
        assert_eq!(g.line_col(1), (1, 1));
        assert_eq!(g.line_col(2), (1, 1));
        assert_eq!(g.line_col(3), (1, 2));
    }

    #[test]
    fn first_line_helpers() {
        let f = SourceFile::new(0, "a.sp", "Title\r\nR1 1 0 1k\n".to_string());
        assert_eq!(f.first_line(), "Title");
        assert_eq!(f.after_first_line(), 7);
        let g = SourceFile::new(1, "b.sp", "only".to_string());
        assert_eq!(g.first_line(), "only");
        assert_eq!(g.after_first_line(), 4);
    }

    #[test]
    fn location_resolves_path_line_and_column() {
        let mut m = SourceMap::new();
        m.add("x.sp", "t\nR1 1 0\n".to_string());
        let loc = m.location(Span::new(0, 2, 4));
        assert_eq!((loc.path.as_str(), loc.line, loc.column), ("x.sp", 2, 1));
    }
}
