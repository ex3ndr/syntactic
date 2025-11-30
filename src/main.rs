mod lang;

fn main() {
    let source = r#"
fn factorial(n: i64) -> i64 {
    if n <= 1 {
        1
    } else {
        n * factorial(n - 1)
    }
}

fn main() {
    x = 42;
    msg = "hello";
    arr = [1, 2, 3];

    if x > 0 && msg == "hello" {
        print(factorial(5));
        print(arr[0]);
    }
}
    "#;

    println!("=== Source ===");
    println!("{}", source);

    println!("\n=== Tokens ===");
    let tokens = lang::lexer::lex(source);
    for token in &tokens {
        println!("  {:?}", token);
    }

    println!("\n=== AST ===");
    match lang::parse(source) {
        Ok(program) => {
            println!("{:#?}", program);
        }
        Err(errors) => {
            eprintln!("Parse errors:");
            for err in errors {
                eprintln!("  {:?}", err);
            }
        }
    }
}
