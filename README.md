# Syntactic

A simple programming language implementation in Rust, featuring a lexer built with [Logos](https://github.com/maciejhirsz/logos) and a parser built with [Chumsky](https://github.com/zesterer/chumsky).

## Features

- **Lexer** - Fast tokenization using Logos
- **Parser** - Parser combinator using Chumsky 0.11 with full span tracking
- **AST** - Clean abstract syntax tree with source location information

## Language Syntax

### Functions

```
fn add(a: i64, b: i64) -> i64 {
    a + b
}

fn main() {
    print(add(1, 2));
}
```

### Variables

```
x = 42;
msg = "hello";
arr = [1, 2, 3];
```

### Control Flow

```
if x > 0 {
    true
} else {
    false
}

while x > 0 {
    x = x - 1;
}
```

### Expressions

- **Literals**: integers (`42`), floats (`3.14`), strings (`"hello"`), booleans (`true`, `false`)
- **Operators**: `+`, `-`, `*`, `/`, `%`, `==`, `!=`, `<`, `>`, `<=`, `>=`, `&&`, `||`, `!`
- **Arrays**: `[1, 2, 3]`
- **Indexing**: `arr[0]`
- **Member access**: `obj.field`
- **Function calls**: `print(x)`

## Project Structure

```
src/
├── main.rs
└── lang/
    ├── mod.rs
    ├── ast.rs      # AST type definitions
    ├── lexer.rs    # Logos-based lexer
    └── parser.rs   # Chumsky-based parser
samples/
└── sample.syn      # Example program
```

## Building

```bash
cargo build
```

## Running

```bash
cargo run
```

## Testing

```bash
cargo test
```

## License

MIT
