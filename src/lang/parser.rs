use chumsky::prelude::*;
use chumsky::input::ValueInput;

use super::ast::*;
use super::lexer::Token;

fn spanned<T>(node: T, span: SimpleSpan) -> Spanned<T> {
    Spanned::new(node, span.start..span.end)
}

pub fn parser<'src, I>() -> impl Parser<'src, I, Program, extra::Err<Rich<'src, Token, SimpleSpan>>>
where
    I: ValueInput<'src, Token = Token, Span = SimpleSpan>,
{
    item_parser()
        .map_with(|item, e| spanned(item, e.span()))
        .repeated()
        .collect()
        .map(|items| Program { items })
}

fn item_parser<'src, I>() -> impl Parser<'src, I, Item, extra::Err<Rich<'src, Token, SimpleSpan>>>
where
    I: ValueInput<'src, Token = Token, Span = SimpleSpan>,
{
    function_parser().map(Item::Function)
}

fn function_parser<'src, I>() -> impl Parser<'src, I, Function, extra::Err<Rich<'src, Token, SimpleSpan>>>
where
    I: ValueInput<'src, Token = Token, Span = SimpleSpan>,
{
    let params = param_parser()
        .separated_by(just(Token::Comma))
        .allow_trailing()
        .collect::<Vec<_>>()
        .delimited_by(just(Token::LParen), just(Token::RParen));

    let return_type = just(Token::Arrow).ignore_then(ident_parser()).or_not();

    just(Token::Fn)
        .ignore_then(ident_parser())
        .then(params)
        .then(return_type)
        .then(block_expr().map_with(|e, extra| spanned(e, extra.span())))
        .map(|(((name, params), return_type), body)| Function {
            name,
            params,
            return_type,
            body,
        })
}

fn param_parser<'src, I>() -> impl Parser<'src, I, Param, extra::Err<Rich<'src, Token, SimpleSpan>>>
where
    I: ValueInput<'src, Token = Token, Span = SimpleSpan>,
{
    let type_annotation = just(Token::Colon).ignore_then(ident_parser()).or_not();

    ident_parser()
        .then(type_annotation)
        .map(|(name, type_annotation)| Param {
            name,
            type_annotation,
        })
}

fn ident_parser<'src, I>() -> impl Parser<'src, I, String, extra::Err<Rich<'src, Token, SimpleSpan>>> + Clone
where
    I: ValueInput<'src, Token = Token, Span = SimpleSpan>,
{
    select! {
        Token::Identifier(name) => name,
    }
}

fn block_expr<'src, I>() -> impl Parser<'src, I, Expr, extra::Err<Rich<'src, Token, SimpleSpan>>>
where
    I: ValueInput<'src, Token = Token, Span = SimpleSpan>,
{
    recursive(|block_expr| {
        let expr = expr_parser(block_expr.clone()).boxed();
        let stmt = statement_parser(block_expr.clone(), expr.clone()).boxed();

        stmt.map_with(|s, e| spanned(s, e.span()))
            .repeated()
            .collect()
            .then(expr.map_with(|e, extra| spanned(e, extra.span())).or_not())
            .delimited_by(just(Token::LBrace), just(Token::RBrace))
            .map(|(statements, expr)| Expr::Block {
                statements,
                expr: expr.map(Box::new),
            })
    })
}

fn statement_parser<'src, I, B, E>(
    block_expr: B,
    expr: E,
) -> impl Parser<'src, I, Statement, extra::Err<Rich<'src, Token, SimpleSpan>>> + Clone
where
    I: ValueInput<'src, Token = Token, Span = SimpleSpan>,
    B: Parser<'src, I, Expr, extra::Err<Rich<'src, Token, SimpleSpan>>> + Clone + 'src,
    E: Parser<'src, I, Expr, extra::Err<Rich<'src, Token, SimpleSpan>>> + Clone + 'src,
{
    let assign_stmt = expr
        .clone()
        .map_with(|e, extra| spanned(e, extra.span()))
        .then_ignore(just(Token::Assign))
        .then(expr.clone().map_with(|e, extra| spanned(e, extra.span())))
        .then_ignore(just(Token::Semicolon))
        .map(|(target, value)| Statement::Assign { target, value });

    let return_stmt = just(Token::Return)
        .ignore_then(expr.clone().map_with(|e, extra| spanned(e, extra.span())).or_not())
        .then_ignore(just(Token::Semicolon))
        .map(Statement::Return);

    let while_stmt = just(Token::While)
        .ignore_then(expr.clone().map_with(|e, extra| spanned(e, extra.span())))
        .then(block_expr.clone().map_with(|e, extra| spanned(e, extra.span())))
        .map(|(condition, body)| Statement::While { condition, body });

    let for_stmt = just(Token::For)
        .ignore_then(ident_parser())
        .then_ignore(select! { Token::Identifier(s) if s == "in" => () })
        .then(expr.clone().map_with(|e, extra| spanned(e, extra.span())))
        .then(block_expr.clone().map_with(|e, extra| spanned(e, extra.span())))
        .map(|((name, iterator), body)| Statement::For {
            name,
            iterator,
            body,
        });

    let expr_stmt = expr
        .map_with(|e, extra| spanned(e, extra.span()))
        .then_ignore(just(Token::Semicolon))
        .map(Statement::Expr);

    choice((assign_stmt, return_stmt, while_stmt, for_stmt, expr_stmt))
}

fn expr_parser<'src, I, B>(
    block_expr: B,
) -> impl Parser<'src, I, Expr, extra::Err<Rich<'src, Token, SimpleSpan>>> + Clone
where
    I: ValueInput<'src, Token = Token, Span = SimpleSpan>,
    B: Parser<'src, I, Expr, extra::Err<Rich<'src, Token, SimpleSpan>>> + Clone + 'src,
{
    recursive(|expr| {
        let literal = select! {
            Token::Integer(n) => Expr::Literal(Literal::Integer(n)),
            Token::Float(n) => Expr::Literal(Literal::Float(n)),
            Token::String(s) => Expr::Literal(Literal::String(s)),
            Token::True => Expr::Literal(Literal::Bool(true)),
            Token::False => Expr::Literal(Literal::Bool(false)),
        };

        let ident = ident_parser().map(Expr::Identifier);

        let array = expr
            .clone()
            .map_with(|e, extra| spanned(e, extra.span()))
            .separated_by(just(Token::Comma))
            .allow_trailing()
            .collect()
            .delimited_by(just(Token::LBracket), just(Token::RBracket))
            .map(Expr::Array);

        let parenthesized = expr
            .clone()
            .delimited_by(just(Token::LParen), just(Token::RParen));

        let if_expr = just(Token::If)
            .ignore_then(expr.clone().map_with(|e, extra| spanned(e, extra.span())))
            .then(block_expr.clone().map_with(|e, extra| spanned(e, extra.span())))
            .then(
                just(Token::Else)
                    .ignore_then(block_expr.clone().map_with(|e, extra| spanned(e, extra.span())))
                    .or_not(),
            )
            .map(|((condition, then_branch), else_branch)| Expr::If {
                condition: Box::new(condition),
                then_branch: Box::new(then_branch),
                else_branch: else_branch.map(Box::new),
            });

        let atom = choice((literal, ident, array, parenthesized, if_expr, block_expr.clone())).boxed();

        // Postfix operations: calls, indexing, member access
        let call_args = expr
            .clone()
            .map_with(|e, extra| spanned(e, extra.span()))
            .separated_by(just(Token::Comma))
            .allow_trailing()
            .collect::<Vec<_>>()
            .delimited_by(just(Token::LParen), just(Token::RParen));

        let index_expr = expr
            .clone()
            .map_with(|e, extra| spanned(e, extra.span()))
            .delimited_by(just(Token::LBracket), just(Token::RBracket));

        let member_name = just(Token::Dot).ignore_then(ident_parser());

        enum Postfix {
            Call(Vec<Spanned<Expr>>),
            Index(Spanned<Expr>),
            Member(String),
        }

        let postfix_op = choice((
            call_args.map(Postfix::Call),
            index_expr.map(Postfix::Index),
            member_name.map(Postfix::Member),
        ));

        let postfix = atom.map_with(|e, extra| spanned(e, extra.span())).foldl(
            postfix_op.map_with(|op, e| (op, e.span())).repeated(),
            |func, (op, span)| {
                let start = func.span.start;
                let node = match op {
                    Postfix::Call(args) => Expr::Call {
                        func: Box::new(func),
                        args,
                    },
                    Postfix::Index(idx) => Expr::Index {
                        expr: Box::new(func),
                        index: Box::new(idx),
                    },
                    Postfix::Member(name) => Expr::Member {
                        expr: Box::new(func),
                        member: name,
                    },
                };
                spanned(node, SimpleSpan::from(start..span.end))
            },
        ).boxed();

        // Unary operators
        let unary_op = select! {
            Token::Minus => UnaryOp::Neg,
            Token::Not => UnaryOp::Not,
        };

        let unary = unary_op
            .map_with(|op, e| (op, e.span()))
            .repeated()
            .collect::<Vec<_>>()
            .then(postfix)
            .map(|(ops, expr)| {
                ops.into_iter().rev().fold(expr, |acc, (op, op_span)| {
                    let span = SimpleSpan::from(op_span.start..acc.span.end);
                    spanned(Expr::Unary { op, expr: Box::new(acc) }, span)
                })
            }).boxed();

        // Binary operators with precedence
        let product = unary.clone().foldl(
            select! {
                Token::Star => BinaryOp::Mul,
                Token::Slash => BinaryOp::Div,
                Token::Percent => BinaryOp::Mod,
            }
            .then(unary)
            .repeated(),
            |left, (op, right)| {
                let span = SimpleSpan::from(left.span.start..right.span.end);
                spanned(Expr::Binary { left: Box::new(left), op, right: Box::new(right) }, span)
            },
        ).boxed();

        let sum = product.clone().foldl(
            select! {
                Token::Plus => BinaryOp::Add,
                Token::Minus => BinaryOp::Sub,
            }
            .then(product)
            .repeated(),
            |left, (op, right)| {
                let span = SimpleSpan::from(left.span.start..right.span.end);
                spanned(Expr::Binary { left: Box::new(left), op, right: Box::new(right) }, span)
            },
        ).boxed();

        let comparison = sum.clone().foldl(
            select! {
                Token::Lt => BinaryOp::Lt,
                Token::Gt => BinaryOp::Gt,
                Token::LtEq => BinaryOp::LtEq,
                Token::GtEq => BinaryOp::GtEq,
            }
            .then(sum)
            .repeated(),
            |left, (op, right)| {
                let span = SimpleSpan::from(left.span.start..right.span.end);
                spanned(Expr::Binary { left: Box::new(left), op, right: Box::new(right) }, span)
            },
        ).boxed();

        let equality = comparison.clone().foldl(
            select! {
                Token::Eq => BinaryOp::Eq,
                Token::NotEq => BinaryOp::NotEq,
            }
            .then(comparison)
            .repeated(),
            |left, (op, right)| {
                let span = SimpleSpan::from(left.span.start..right.span.end);
                spanned(Expr::Binary { left: Box::new(left), op, right: Box::new(right) }, span)
            },
        ).boxed();

        let logical_and = equality.clone().foldl(
            just(Token::And).to(BinaryOp::And).then(equality).repeated(),
            |left, (op, right)| {
                let span = SimpleSpan::from(left.span.start..right.span.end);
                spanned(Expr::Binary { left: Box::new(left), op, right: Box::new(right) }, span)
            },
        ).boxed();

        let logical_or = logical_and.clone().foldl(
            just(Token::Or).to(BinaryOp::Or).then(logical_and).repeated(),
            |left, (op, right)| {
                let span = SimpleSpan::from(left.span.start..right.span.end);
                spanned(Expr::Binary { left: Box::new(left), op, right: Box::new(right) }, span)
            },
        ).boxed();

        logical_or.map(|s| s.node)
    })
}

pub fn parse(input: &str) -> Result<Program, Vec<Rich<'static, Token, SimpleSpan>>> {
    let tokens: Vec<_> = super::lexer::lex_spanned(input)
        .into_iter()
        .map(|(tok, span)| (tok, SimpleSpan::from(span)))
        .collect();
    let len = input.len();
    let eoi = SimpleSpan::from(len..len);

    parser()
        .parse(tokens.as_slice().map(eoi, |(t, s)| (t, s)))
        .into_result()
        .map_err(|errors| errors.into_iter().map(|e| e.into_owned()).collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_empty_function() {
        let result = parse("fn main() {}");
        assert!(result.is_ok(), "Parse failed: {:?}", result);
        let program = result.unwrap();
        assert_eq!(program.items.len(), 1);
        match &program.items[0].node {
            Item::Function(f) => {
                assert_eq!(f.name, "main");
                assert!(f.params.is_empty());
            }
        }
    }

    #[test]
    fn test_parse_function_with_params() {
        let result = parse("fn add(a, b) { a + b }");
        assert!(result.is_ok(), "Parse failed: {:?}", result);
        let program = result.unwrap();
        match &program.items[0].node {
            Item::Function(f) => {
                assert_eq!(f.name, "add");
                assert_eq!(f.params.len(), 2);
            }
        }
    }

    #[test]
    fn test_parse_assignment() {
        let result = parse("fn main() { x = 42; }");
        assert!(result.is_ok(), "Parse failed: {:?}", result);
    }

    #[test]
    fn test_parse_arithmetic() {
        let result = parse("fn main() { 1 + 2 * 3 }");
        assert!(result.is_ok(), "Parse failed: {:?}", result);
    }

    #[test]
    fn test_parse_if_expression() {
        let result = parse("fn main() { if x > 0 { true } else { false } }");
        assert!(result.is_ok(), "Parse failed: {:?}", result);
    }

    #[test]
    fn test_parse_function_call() {
        let result = parse("fn main() { print(42); }");
        assert!(result.is_ok(), "Parse failed: {:?}", result);
    }

    #[test]
    fn test_parse_array() {
        let result = parse("fn main() { [1, 2, 3] }");
        assert!(result.is_ok(), "Parse failed: {:?}", result);
    }

    #[test]
    fn test_parse_member_access() {
        let result = parse("fn main() { obj.field }");
        assert!(result.is_ok(), "Parse failed: {:?}", result);
    }

    #[test]
    fn test_parse_unary() {
        let result = parse("fn main() { -x }");
        assert!(result.is_ok(), "Parse failed: {:?}", result);
    }

    #[test]
    fn test_parse_multiple_functions() {
        let result = parse("fn foo() {} fn bar() {}");
        assert!(result.is_ok(), "Parse failed: {:?}", result);
        assert_eq!(result.unwrap().items.len(), 2);
    }
}
