//! Error type shared by the lexer, parser, expression evaluator and expander.

use std::fmt;

use crate::source::{Location, SourceFile, Span};

/// What went wrong. The [`Display`](fmt::Display) implementation is the
/// stable snake_case token that appears in `error[...]` in error messages.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum ErrorKind {
    /// The input was not valid UTF-8, or a file could not be read.
    Io,
    /// A character that cannot start any token.
    UnexpectedChar,
    /// A `{` without a matching `}`.
    UnclosedBrace,
    /// A `"` quote that never closes.
    UnterminatedQuote,
    /// A continuation line (`+`) with no statement to continue.
    UnexpectedContinuation,
    /// A numeric literal that is not well formed.
    MalformedNumber,
    /// A numeric literal that overflows to infinity.
    NumberOutOfRange,
    /// A token that no grammar rule accepts at this position.
    UnexpectedToken,
    /// Tokens left over after a complete statement.
    TrailingTokens,
    /// An element type outside the linear subset (`M`, `Q`, `B`, ...).
    UnsupportedElement,
    /// A dot card outside the supported set.
    UnsupportedCard,
    /// A source waveform outside the supported set.
    UnsupportedWaveform,
    /// A syntax form this parser does not handle (for example `poly(`).
    UnsupportedSyntax,
    /// Two elements, parameters or subcircuits with the same name.
    DuplicateName,
    /// An `X` instance naming a subcircuit that is never defined.
    UnknownSubcircuit,
    /// A subcircuit instance with the wrong number of nodes or parameters.
    ArityMismatch,
    /// A parameter name that the element or subcircuit does not accept.
    UnknownParameter,
    /// An identifier that is neither a parameter nor a function.
    UndefinedParameter,
    /// A function that is not in the expression language.
    UnknownFunction,
    /// A call with the wrong number of arguments.
    UnknownFunctionArity,
    /// An expression nested deeper than the recursion limit.
    ExpressionTooDeep,
    /// A subcircuit that instantiates itself, directly or indirectly.
    RecursiveSubcircuit,
    /// A subcircuit instantiated deeper than the expansion limit.
    ExpansionTooDeep,
    /// `.subckt` definitions nested deeper than the parser's limit.
    NestingTooDeep,
    /// An `.include` or `.lib` chain that is too deep or cyclic.
    IncludeTooDeep,
    IncludeCycle,
    /// A file or the sum of all files exceeds the configured size limit.
    FileTooLarge,
    /// A library section that was requested but never found.
    LibSectionNotFound,
    /// A `.lib section` card outside a library file.
    MisplacedLibSection,
    /// An `.endl` where no library section is being read: at the top level,
    /// or in a file reached by `.include` or by `.lib` without a section.
    MisplacedEndl,
    /// An `.ends` with no open `.subckt`, or naming another subcircuit.
    MisplacedEnds,
    /// A `.subckt` that is never closed.
    UnclosedSubckt,
    /// A card that is not allowed inside a `.subckt` body.
    CardNotAllowedInSubckt,
    /// A voltage source named by `F`/`H` that does not exist.
    UnknownVoltageSource,
    /// An inductor named by `K` that does not exist or is not an inductor.
    UnknownInductor,
    /// A value that evaluated to infinity or not-a-number.
    NonFiniteValue,
}

impl fmt::Display for ErrorKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let token = match self {
            ErrorKind::Io => "io",
            ErrorKind::UnexpectedChar => "unexpected_char",
            ErrorKind::UnclosedBrace => "unclosed_brace",
            ErrorKind::UnterminatedQuote => "unterminated_quote",
            ErrorKind::UnexpectedContinuation => "unexpected_continuation",
            ErrorKind::MalformedNumber => "malformed_number",
            ErrorKind::NumberOutOfRange => "number_out_of_range",
            ErrorKind::UnexpectedToken => "unexpected_token",
            ErrorKind::TrailingTokens => "trailing_tokens",
            ErrorKind::UnsupportedElement => "unsupported_element",
            ErrorKind::UnsupportedCard => "unsupported_card",
            ErrorKind::UnsupportedWaveform => "unsupported_waveform",
            ErrorKind::UnsupportedSyntax => "unsupported_syntax",
            ErrorKind::DuplicateName => "duplicate_name",
            ErrorKind::UnknownSubcircuit => "unknown_subcircuit",
            ErrorKind::ArityMismatch => "arity_mismatch",
            ErrorKind::UnknownParameter => "unknown_parameter",
            ErrorKind::UndefinedParameter => "undefined_parameter",
            ErrorKind::UnknownFunction => "unknown_function",
            ErrorKind::UnknownFunctionArity => "unknown_function_arity",
            ErrorKind::ExpressionTooDeep => "expression_too_deep",
            ErrorKind::RecursiveSubcircuit => "recursive_subcircuit",
            ErrorKind::ExpansionTooDeep => "expansion_too_deep",
            ErrorKind::NestingTooDeep => "nesting_too_deep",
            ErrorKind::IncludeTooDeep => "include_too_deep",
            ErrorKind::IncludeCycle => "include_cycle",
            ErrorKind::FileTooLarge => "file_too_large",
            ErrorKind::LibSectionNotFound => "lib_section_not_found",
            ErrorKind::MisplacedLibSection => "misplaced_lib_section",
            ErrorKind::MisplacedEndl => "misplaced_endl",
            ErrorKind::MisplacedEnds => "misplaced_ends",
            ErrorKind::UnclosedSubckt => "unclosed_subckt",
            ErrorKind::CardNotAllowedInSubckt => "card_not_allowed_in_subckt",
            ErrorKind::UnknownVoltageSource => "unknown_voltage_source",
            ErrorKind::UnknownInductor => "unknown_inductor",
            ErrorKind::NonFiniteValue => "non_finite_value",
        };
        f.write_str(token)
    }
}

/// An error with its position resolved to file, line and column.
///
/// The [`Display`](fmt::Display) implementation is
/// `path:line:column: error[kind]: message`, so every error names its file,
/// line and column.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Error {
    pub kind: ErrorKind,
    pub span: Span,
    pub location: Location,
    pub message: String,
}

impl Error {
    /// Builds an error, resolving `span` to a line and column in `file`.
    pub fn new(kind: ErrorKind, span: Span, file: &SourceFile, message: impl Into<String>) -> Self {
        Error {
            kind,
            span,
            location: file.location(span.start as usize),
            message: message.into(),
        }
    }

    pub fn path(&self) -> &str {
        &self.location.path
    }

    pub fn line(&self) -> usize {
        self.location.line
    }

    pub fn column(&self) -> usize {
        self.location.column
    }
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{}:{}:{}: error[{}]: {}",
            self.location.path, self.location.line, self.location.column, self.kind, self.message
        )
    }
}

impl std::error::Error for Error {}

pub type Result<T> = std::result::Result<T, Error>;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn display_names_file_line_column_and_kind() {
        let file = SourceFile::new(0, "deck.sp", "title\nR1 1 0\n".to_string());
        let err = Error::new(
            ErrorKind::TrailingTokens,
            Span::new(0, 9, 11),
            &file,
            "oops",
        );
        assert_eq!(err.to_string(), "deck.sp:2:4: error[trailing_tokens]: oops");
        assert_eq!((err.line(), err.column()), (2, 4));
    }

    #[test]
    fn every_kind_displays_as_a_snake_case_token() {
        let kinds = [
            ErrorKind::Io,
            ErrorKind::UnexpectedChar,
            ErrorKind::UnclosedBrace,
            ErrorKind::UnterminatedQuote,
            ErrorKind::UnexpectedContinuation,
            ErrorKind::MalformedNumber,
            ErrorKind::NumberOutOfRange,
            ErrorKind::UnexpectedToken,
            ErrorKind::TrailingTokens,
            ErrorKind::UnsupportedElement,
            ErrorKind::UnsupportedCard,
            ErrorKind::UnsupportedWaveform,
            ErrorKind::UnsupportedSyntax,
            ErrorKind::DuplicateName,
            ErrorKind::UnknownSubcircuit,
            ErrorKind::ArityMismatch,
            ErrorKind::UnknownParameter,
            ErrorKind::UndefinedParameter,
            ErrorKind::UnknownFunction,
            ErrorKind::UnknownFunctionArity,
            ErrorKind::ExpressionTooDeep,
            ErrorKind::RecursiveSubcircuit,
            ErrorKind::ExpansionTooDeep,
            ErrorKind::NestingTooDeep,
            ErrorKind::IncludeTooDeep,
            ErrorKind::IncludeCycle,
            ErrorKind::FileTooLarge,
            ErrorKind::LibSectionNotFound,
            ErrorKind::MisplacedLibSection,
            ErrorKind::MisplacedEndl,
            ErrorKind::MisplacedEnds,
            ErrorKind::UnclosedSubckt,
            ErrorKind::CardNotAllowedInSubckt,
            ErrorKind::UnknownVoltageSource,
            ErrorKind::UnknownInductor,
            ErrorKind::NonFiniteValue,
        ];
        for kind in kinds {
            let token = kind.to_string();
            assert!(
                token.chars().all(|c| c.is_ascii_lowercase() || c == '_'),
                "{token}"
            );
        }
    }
}
