use logos::Logos;

pub type Span = std::ops::Range<usize>;
pub type Spanned<T> = (T, Span);

#[derive(Logos, Debug, PartialEq, Clone)]
#[logos(skip r"[ \t\r\n\f]+")]
pub enum Token {
    // Keywords
    #[token("fn")]
    Fn,
    #[token("if")]
    If,
    #[token("else")]
    Else,
    #[token("while")]
    While,
    #[token("for")]
    For,
    #[token("return")]
    Return,
    #[token("true")]
    True,
    #[token("false")]
    False,

    // Identifiers
    #[regex(r"[a-zA-Z_][a-zA-Z0-9_]*", |lex| lex.slice().to_string())]
    Identifier(String),

    // Numbers
    #[regex(r"[0-9]+", |lex| lex.slice().parse::<i64>().unwrap())]
    Integer(i64),

    #[regex(r"[0-9]+\.[0-9]+", |lex| lex.slice().parse::<f64>().unwrap())]
    Float(f64),

    // Strings
    #[regex(r#""([^"\\]|\\.)*""#, |lex| {
        let s = lex.slice();
        s[1..s.len()-1].to_string()
    })]
    String(String),

    // Brackets
    #[token("(")]
    LParen,
    #[token(")")]
    RParen,
    #[token("{")]
    LBrace,
    #[token("}")]
    RBrace,
    #[token("[")]
    LBracket,
    #[token("]")]
    RBracket,

    // Operators
    #[token("+")]
    Plus,
    #[token("-")]
    Minus,
    #[token("*")]
    Star,
    #[token("/")]
    Slash,
    #[token("%")]
    Percent,
    #[token("=")]
    Assign,
    #[token("==")]
    Eq,
    #[token("!=")]
    NotEq,
    #[token("<")]
    Lt,
    #[token(">")]
    Gt,
    #[token("<=")]
    LtEq,
    #[token(">=")]
    GtEq,
    #[token("&&")]
    And,
    #[token("||")]
    Or,
    #[token("!")]
    Not,

    // Punctuation
    #[token(",")]
    Comma,
    #[token(";")]
    Semicolon,
    #[token(":")]
    Colon,
    #[token("->")]
    Arrow,
    #[token(".")]
    Dot,
}

pub fn lex(input: &str) -> Vec<Token> {
    Token::lexer(input)
        .filter_map(|result| result.ok())
        .collect()
}

pub fn lex_spanned(input: &str) -> Vec<Spanned<Token>> {
    Token::lexer(input)
        .spanned()
        .filter_map(|(result, span)| result.ok().map(|tok| (tok, span)))
        .collect()
}


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_keywords() {
        let tokens = lex("fn if else while for return true false");
        assert_eq!(
            tokens,
            vec![
                Token::Fn,
                Token::If,
                Token::Else,
                Token::While,
                Token::For,
                Token::Return,
                Token::True,
                Token::False,
            ]
        );
    }

    #[test]
    fn test_identifiers() {
        let tokens = lex("foo bar _test myVar123");
        assert_eq!(
            tokens,
            vec![
                Token::Identifier("foo".to_string()),
                Token::Identifier("bar".to_string()),
                Token::Identifier("_test".to_string()),
                Token::Identifier("myVar123".to_string()),
            ]
        );
    }

    #[test]
    fn test_numbers() {
        let tokens = lex("42 123 3.14 0.5");
        assert_eq!(
            tokens,
            vec![
                Token::Integer(42),
                Token::Integer(123),
                Token::Float(3.14),
                Token::Float(0.5),
            ]
        );
    }

    #[test]
    fn test_strings() {
        let tokens = lex(r#""hello" "world" "with spaces""#);
        assert_eq!(
            tokens,
            vec![
                Token::String("hello".to_string()),
                Token::String("world".to_string()),
                Token::String("with spaces".to_string()),
            ]
        );
    }

    #[test]
    fn test_string_with_escapes() {
        let tokens = lex(r#""hello\"world""#);
        assert_eq!(
            tokens,
            vec![Token::String(r#"hello\"world"#.to_string())]
        );
    }

    #[test]
    fn test_brackets() {
        let tokens = lex("(){}[]");
        assert_eq!(
            tokens,
            vec![
                Token::LParen,
                Token::RParen,
                Token::LBrace,
                Token::RBrace,
                Token::LBracket,
                Token::RBracket,
            ]
        );
    }

    #[test]
    fn test_operators() {
        let tokens = lex("+ - * / % = == != < > <= >= && || !");
        assert_eq!(
            tokens,
            vec![
                Token::Plus,
                Token::Minus,
                Token::Star,
                Token::Slash,
                Token::Percent,
                Token::Assign,
                Token::Eq,
                Token::NotEq,
                Token::Lt,
                Token::Gt,
                Token::LtEq,
                Token::GtEq,
                Token::And,
                Token::Or,
                Token::Not,
            ]
        );
    }

    #[test]
    fn test_punctuation() {
        let tokens = lex(", ; : -> .");
        assert_eq!(
            tokens,
            vec![
                Token::Comma,
                Token::Semicolon,
                Token::Colon,
                Token::Arrow,
                Token::Dot,
            ]
        );
    }

    #[test]
    fn test_complex_expression() {
        let tokens = lex("x = 42;");
        assert_eq!(
            tokens,
            vec![
                Token::Identifier("x".to_string()),
                Token::Assign,
                Token::Integer(42),
                Token::Semicolon,
            ]
        );
    }

    #[test]
    fn test_function_definition() {
        let tokens = lex("fn add(a, b) { return a + b; }");
        assert_eq!(
            tokens,
            vec![
                Token::Fn,
                Token::Identifier("add".to_string()),
                Token::LParen,
                Token::Identifier("a".to_string()),
                Token::Comma,
                Token::Identifier("b".to_string()),
                Token::RParen,
                Token::LBrace,
                Token::Return,
                Token::Identifier("a".to_string()),
                Token::Plus,
                Token::Identifier("b".to_string()),
                Token::Semicolon,
                Token::RBrace,
            ]
        );
    }

    #[test]
    fn test_if_expression() {
        let tokens = lex("if x > 0 { true } else { false }");
        assert_eq!(
            tokens,
            vec![
                Token::If,
                Token::Identifier("x".to_string()),
                Token::Gt,
                Token::Integer(0),
                Token::LBrace,
                Token::True,
                Token::RBrace,
                Token::Else,
                Token::LBrace,
                Token::False,
                Token::RBrace,
            ]
        );
    }
}
