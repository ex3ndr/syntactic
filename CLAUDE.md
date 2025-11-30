# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## Build Commands

```bash
cargo build          # Build the project
cargo run            # Run the main program (demos lexer + parser)
cargo test           # Run all tests
cargo test lexer     # Run lexer tests only
cargo test parser    # Run parser tests only
```

## Architecture

Syntactic is a programming language implementation with a Logos-based lexer and Chumsky 0.11 parser.

### Pipeline: Source → Tokens → AST

```
src/lang/
├── lexer.rs   # Logos tokenizer: source string → Vec<Token>
├── parser.rs  # Chumsky parser: tokens → Program AST
├── ast.rs     # AST type definitions with span tracking
└── mod.rs     # Re-exports lang::parse() as main entry point
```

### Key Design Decisions

**Spanned AST**: All AST nodes are wrapped in `Spanned<T>` which pairs the node with its source location (`Range<usize>`). This enables error reporting with line/column info.

**Expression-based language**: Blocks (`{ ... }`) are expressions that return their final expression value. `if/else` is also an expression.

**Chumsky 0.11 specifics**:
- Uses `ValueInput` trait for generic input handling
- Parsers use `.boxed()` extensively to prevent linker symbol length overflow
- Binary operators use `foldl` with `.repeated()` for proper precedence handling

**Operator precedence** (lowest to highest):
1. `||` (logical or)
2. `&&` (logical and)
3. `==`, `!=` (equality)
4. `<`, `>`, `<=`, `>=` (comparison)
5. `+`, `-` (additive)
6. `*`, `/`, `%` (multiplicative)
7. `-`, `!` (unary prefix)
8. `()`, `[]`, `.` (postfix: calls, indexing, member access)

### Entry Point

```rust
use lang::parse;
let program: Result<Program, Vec<Rich<Token>>> = parse(source_code);
```
- Look at docs/README.md to find development principles