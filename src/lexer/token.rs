//! Token definitions for the lexer.

use logos::Logos;
use std::fmt;

/// All tokens recognized by the lexer.
#[derive(Logos, Debug, Clone, PartialEq)]
pub enum Token {
    // ==================== Literals ====================

    /// Integer literal: 42, -17, 1_000_000, 0xFF, 0b1010, 0o777
    #[regex(r"-?[0-9][0-9_]*", parse_int)]
    #[regex(r"0x[0-9a-fA-F][0-9a-fA-F_]*", parse_hex)]
    #[regex(r"0b[01][01_]*", parse_binary)]
    #[regex(r"0o[0-7][0-7_]*", parse_octal)]
    Int(i64),

    /// Float literal: 3.14, -0.5, 1e10, 2.5e-3
    #[regex(r"-?[0-9][0-9_]*\.[0-9][0-9_]*([eE][+-]?[0-9]+)?", parse_float)]
    #[regex(r"-?[0-9][0-9_]*[eE][+-]?[0-9]+", parse_float)]
    Float(f64),

    /// String literal: "hello", "line1\nline2"
    #[regex(r#""([^"\\]|\\.)*""#, parse_string)]
    String(String),

    /// Character literal: 'a', '\n'
    #[regex(r"'([^'\\]|\\.)'", parse_char)]
    Char(char),

    // ==================== Keywords ====================

    /// `let` - binding introduction
    #[token("let")]
    Let,

    /// `fun` - named function definition (allows recursion)
    #[token("fun")]
    Fun,

    /// `if` - conditional expression
    #[token("if")]
    If,

    /// `then` - then branch of if
    #[token("then")]
    Then,

    /// `else` - else branch of if
    #[token("else")]
    Else,

    /// `match` - pattern matching
    #[token("match")]
    Match,

    /// `with` - used with match
    #[token("with")]
    With,

    /// `type` - type definition
    #[token("type")]
    Type,

    /// `module` - module declaration
    #[token("module")]
    Module,

    /// `import` - import declaration
    #[token("import")]
    Import,

    /// `export` - export modifier
    #[token("export")]
    Export,

    /// `as` - alias in imports
    #[token("as")]
    As,

    /// `in` - used in let-in expressions
    #[token("in")]
    In,

    // ==================== Built-in Functions ====================

    /// `say` - print/output
    #[token("say")]
    Say,

    /// `ask` - input/read
    #[token("ask")]
    Ask,

    /// `panic` - unrecoverable error
    #[token("panic")]
    Panic,

    // ==================== Boolean Literals ====================

    /// `true`
    #[token("true")]
    True,

    /// `false`
    #[token("false")]
    False,

    // ==================== Option/Result Constructors ====================

    /// `Some` - Some value
    #[token("Some")]
    Some,

    /// `None` - No value
    #[token("None")]
    None,

    /// `Ok` - Success result
    #[token("Ok")]
    Ok,

    /// `Err` - Error result
    #[token("Err")]
    Err,

    // ==================== Friendly Operators (Keywords) ====================

    /// `and` - logical and (alternative to &&)
    #[token("and")]
    And,

    /// `or` - logical or (alternative to ||)
    #[token("or")]
    Or,

    /// `not` - logical not (alternative to !)
    #[token("not")]
    Not,

    /// `is` - equality (alternative to ==)
    #[token("is")]
    Is,

    /// `isnt` - inequality (alternative to !=)
    #[token("isnt")]
    Isnt,

    // ==================== Arithmetic Operators ====================

    /// `+`
    #[token("+")]
    Plus,

    /// `-`
    #[token("-")]
    Minus,

    /// `*`
    #[token("*")]
    Star,

    /// `/`
    #[token("/")]
    Slash,

    /// `//` - floor division
    #[token("//")]
    SlashSlash,

    /// `%`
    #[token("%")]
    Percent,

    /// `**` - power
    #[token("**")]
    StarStar,

    // ==================== Comparison Operators ====================

    /// `==`
    #[token("==")]
    EqEq,

    /// `!=`
    #[token("!=")]
    NotEq,

    /// `<`
    #[token("<")]
    Lt,

    /// `>`
    #[token(">")]
    Gt,

    /// `<=`
    #[token("<=")]
    LtEq,

    /// `>=`
    #[token(">=")]
    GtEq,

    // ==================== Logical Operators ====================

    /// `&&`
    #[token("&&")]
    AndAnd,

    /// `||`
    #[token("||")]
    OrOr,

    /// `!`
    #[token("!")]
    Bang,

    // ==================== List/String Operators ====================

    /// `::` - cons
    #[token("::")]
    ColonColon,

    /// `++` - concatenation
    #[token("++")]
    PlusPlus,

    // ==================== Pipeline/Composition ====================

    /// `|>` - pipeline (forward)
    #[token("|>")]
    Pipe,

    /// `<|` - pipeline (backward)
    #[token("<|")]
    ReversePipe,

    /// `>>` - function composition (forward)
    #[token(">>")]
    ComposeRight,

    /// `<<` - function composition (backward)
    #[token("<<")]
    ComposeLeft,

    // ==================== Range Operators ====================

    /// `..` - range (exclusive)
    #[token("..")]
    DotDot,

    /// `..=` - range (inclusive)
    #[token("..=")]
    DotDotEq,

    // ==================== Arrow ====================

    /// `->` - function arrow, lambda
    #[token("->")]
    Arrow,

    /// `=>` - alternative arrow (for match arms)
    #[token("=>")]
    FatArrow,

    // ==================== Delimiters ====================

    /// `(`
    #[token("(")]
    LParen,

    /// `)`
    #[token(")")]
    RParen,

    /// `[`
    #[token("[")]
    LBracket,

    /// `]`
    #[token("]")]
    RBracket,

    /// `{`
    #[token("{")]
    LBrace,

    /// `}`
    #[token("}")]
    RBrace,

    // ==================== Punctuation ====================

    /// `,`
    #[token(",")]
    Comma,

    /// `.`
    #[token(".")]
    Dot,

    /// `:`
    #[token(":")]
    Colon,

    /// `|`
    #[token("|")]
    Bar,

    /// `_`
    #[token("_", priority = 3)]
    Underscore,

    /// `=`
    #[token("=")]
    Eq,

    /// `\`
    #[token("\\")]
    Backslash,

    /// `<-`
    #[token("<-")]
    LeftArrow,

    // ==================== Identifiers ====================

    /// Lowercase identifier: foo, bar_baz, camelCase
    #[regex(r"[a-z][a-zA-Z0-9_]*'?", |lex| lex.slice().to_string())]
    Ident(String),

    /// Uppercase identifier (type/constructor): Int, Option, Node
    #[regex(r"[A-Z][a-zA-Z0-9_]*'?", |lex| lex.slice().to_string())]
    UpperIdent(String),

    // ==================== Comments & Whitespace ====================

    /// Single-line comment: -- ...
    #[regex(r"--[^\n]*")]
    Comment,

    /// Multi-line comment start: {-
    #[token("{-")]
    MultiLineCommentStart,

    /// Multi-line comment end: -}
    #[token("-}")]
    MultiLineCommentEnd,

    /// Whitespace (spaces and tabs) - skipped by default
    #[regex(r"[ \t]+", logos::skip)]
    Whitespace,

    /// Newline
    #[regex(r"\n|\r\n")]
    Newline,

    /// End of file
    Eof,
}

impl Token {
    /// Check if this token is a keyword.
    pub fn is_keyword(&self) -> bool {
        matches!(
            self,
            Token::Let
                | Token::Fun
                | Token::If
                | Token::Then
                | Token::Else
                | Token::Match
                | Token::With
                | Token::Type
                | Token::Module
                | Token::Import
                | Token::Export
                | Token::As
                | Token::In
                | Token::Say
                | Token::Ask
                | Token::Panic
                | Token::True
                | Token::False
                | Token::Some
                | Token::None
                | Token::Ok
                | Token::Err
                | Token::And
                | Token::Or
                | Token::Not
                | Token::Is
                | Token::Isnt
        )
    }

    /// Check if this token can start an expression.
    pub fn can_start_expr(&self) -> bool {
        matches!(
            self,
            Token::Int(_)
                | Token::Float(_)
                | Token::String(_)
                | Token::Char(_)
                | Token::True
                | Token::False
                | Token::Ident(_)
                | Token::UpperIdent(_)
                | Token::LParen
                | Token::LBracket
                | Token::LBrace
                | Token::If
                | Token::Match
                | Token::Let
                | Token::Fun
                | Token::Backslash
                | Token::Minus
                | Token::Not
                | Token::Bang
                | Token::Say
                | Token::Ask
                | Token::Panic
                | Token::Some
                | Token::None
                | Token::Ok
                | Token::Err
                | Token::Underscore
        )
    }

    /// Check if this token is a binary operator.
    pub fn is_binary_op(&self) -> bool {
        matches!(
            self,
            Token::Plus
                | Token::Minus
                | Token::Star
                | Token::Slash
                | Token::SlashSlash
                | Token::Percent
                | Token::StarStar
                | Token::EqEq
                | Token::NotEq
                | Token::Lt
                | Token::Gt
                | Token::LtEq
                | Token::GtEq
                | Token::And
                | Token::AndAnd
                | Token::Or
                | Token::OrOr
                | Token::Is
                | Token::Isnt
                | Token::ColonColon
                | Token::PlusPlus
                | Token::Pipe
                | Token::ReversePipe
                | Token::ComposeRight
                | Token::ComposeLeft
                | Token::DotDot
                | Token::DotDotEq
        )
    }

    /// Get a human-readable description of this token.
    pub fn description(&self) -> &'static str {
        match self {
            Token::Int(_) => "integer",
            Token::Float(_) => "float",
            Token::String(_) => "string",
            Token::Char(_) => "character",
            Token::Let => "'let'",
            Token::Fun => "'fun'",
            Token::If => "'if'",
            Token::Then => "'then'",
            Token::Else => "'else'",
            Token::Match => "'match'",
            Token::With => "'with'",
            Token::Type => "'type'",
            Token::Module => "'module'",
            Token::Import => "'import'",
            Token::Export => "'export'",
            Token::As => "'as'",
            Token::In => "'in'",
            Token::Say => "'say'",
            Token::Ask => "'ask'",
            Token::Panic => "'panic'",
            Token::True => "'true'",
            Token::False => "'false'",
            Token::Some => "'Some'",
            Token::None => "'None'",
            Token::Ok => "'Ok'",
            Token::Err => "'Err'",
            Token::And => "'and'",
            Token::Or => "'or'",
            Token::Not => "'not'",
            Token::Is => "'is'",
            Token::Isnt => "'isnt'",
            Token::Plus => "'+'",
            Token::Minus => "'-'",
            Token::Star => "'*'",
            Token::Slash => "'/'",
            Token::SlashSlash => "'//'",
            Token::Percent => "'%'",
            Token::StarStar => "'**'",
            Token::EqEq => "'=='",
            Token::NotEq => "'!='",
            Token::Lt => "'<'",
            Token::Gt => "'>'",
            Token::LtEq => "'<='",
            Token::GtEq => "'>='",
            Token::AndAnd => "'&&'",
            Token::OrOr => "'||'",
            Token::Bang => "'!'",
            Token::ColonColon => "'::'",
            Token::PlusPlus => "'++'",
            Token::Pipe => "'|>'",
            Token::ReversePipe => "'<|'",
            Token::ComposeRight => "'>>'",
            Token::ComposeLeft => "'<<'",
            Token::DotDot => "'..'",
            Token::DotDotEq => "'..='",
            Token::Arrow => "'->'",
            Token::FatArrow => "'=>'",
            Token::LParen => "'('",
            Token::RParen => "')'",
            Token::LBracket => "'['",
            Token::RBracket => "']'",
            Token::LBrace => "'{'",
            Token::RBrace => "'}'",
            Token::Comma => "','",
            Token::Dot => "'.'",
            Token::Colon => "':'",
            Token::Bar => "'|'",
            Token::Underscore => "'_'",
            Token::Eq => "'='",
            Token::Backslash => "'\\'",
            Token::LeftArrow => "'<-'",
            Token::Ident(_) => "identifier",
            Token::UpperIdent(_) => "type name",
            Token::Comment => "comment",
            Token::MultiLineCommentStart => "'{-'",
            Token::MultiLineCommentEnd => "'-}'",
            Token::Whitespace => "whitespace",
            Token::Newline => "newline",
            Token::Eof => "end of file",
        }
    }
}

impl fmt::Display for Token {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Token::Int(n) => write!(f, "{}", n),
            Token::Float(n) => write!(f, "{}", n),
            Token::String(s) => write!(f, "\"{}\"", s),
            Token::Char(c) => write!(f, "'{}'", c),
            Token::Ident(s) | Token::UpperIdent(s) => write!(f, "{}", s),
            _ => write!(f, "{}", self.description()),
        }
    }
}

// ==================== Parsing Helpers ====================

fn parse_int(lex: &logos::Lexer<Token>) -> Option<i64> {
    let s: String = lex.slice().chars().filter(|c| *c != '_').collect();
    s.parse().ok()
}

fn parse_hex(lex: &logos::Lexer<Token>) -> Option<i64> {
    let s: String = lex.slice()[2..].chars().filter(|c| *c != '_').collect();
    i64::from_str_radix(&s, 16).ok()
}

fn parse_binary(lex: &logos::Lexer<Token>) -> Option<i64> {
    let s: String = lex.slice()[2..].chars().filter(|c| *c != '_').collect();
    i64::from_str_radix(&s, 2).ok()
}

fn parse_octal(lex: &logos::Lexer<Token>) -> Option<i64> {
    let s: String = lex.slice()[2..].chars().filter(|c| *c != '_').collect();
    i64::from_str_radix(&s, 8).ok()
}

fn parse_float(lex: &logos::Lexer<Token>) -> Option<f64> {
    let s: String = lex.slice().chars().filter(|c| *c != '_').collect();
    s.parse().ok()
}

fn parse_string(lex: &logos::Lexer<Token>) -> Option<String> {
    let s = lex.slice();
    // Remove quotes
    let inner = &s[1..s.len() - 1];
    // Process escape sequences
    unescape_string(inner)
}

fn parse_char(lex: &logos::Lexer<Token>) -> Option<char> {
    let s = lex.slice();
    let inner = &s[1..s.len() - 1];
    if inner.starts_with('\\') {
        unescape_char(&inner[1..])
    } else {
        inner.chars().next()
    }
}

fn unescape_string(s: &str) -> Option<String> {
    let mut result = String::new();
    let mut chars = s.chars().peekable();

    while let Some(c) = chars.next() {
        if c == '\\' {
            match chars.next()? {
                'n' => result.push('\n'),
                'r' => result.push('\r'),
                't' => result.push('\t'),
                '\\' => result.push('\\'),
                '"' => result.push('"'),
                '\'' => result.push('\''),
                '0' => result.push('\0'),
                'x' => {
                    let hi = chars.next()?.to_digit(16)?;
                    let lo = chars.next()?.to_digit(16)?;
                    result.push(char::from_u32(hi * 16 + lo)?);
                }
                'u' => {
                    if chars.next()? != '{' {
                        return None;
                    }
                    let mut code = 0u32;
                    while let Some(&c) = chars.peek() {
                        if c == '}' {
                            chars.next();
                            break;
                        }
                        code = code * 16 + chars.next()?.to_digit(16)?;
                    }
                    result.push(char::from_u32(code)?);
                }
                _ => return None,
            }
        } else {
            result.push(c);
        }
    }

    Some(result)
}

fn unescape_char(s: &str) -> Option<char> {
    match s {
        "n" => Some('\n'),
        "r" => Some('\r'),
        "t" => Some('\t'),
        "\\" => Some('\\'),
        "\"" => Some('"'),
        "'" => Some('\''),
        "0" => Some('\0'),
        _ => None,
    }
}
