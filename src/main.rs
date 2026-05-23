/// Concepts Covered: Basic syntax, variables, functions, control flow (if, match), I/O
///
/// What You'll Build: A simple calculator that reads two numbers and an operator (+, -, *, /) 
/// from the command line and prints the result.
///
/// This project introduces you to Rust's basics: reading user input, working with different data 
/// types, and using match expressions for control flow. You'll quickly encounter Rust's strict 
/// type system and learn how to handle parsing errors gracefully.
///
/// Stretch Goal: Add support for parentheses or additional operations like exponentiation and modulo.

use std::io;

enum Token {
    Num(f64),
    Op(char),
}

fn tokenize(expr: &str) -> Result<Vec<Token>, String> {
    let mut tokens = Vec::new();
    let mut i = 0;
    let chars: Vec<char> = expr.chars().collect();

    while i < chars.len() {
        let c = chars[i];
        if c.is_whitespace() {
            i += 1;
            continue;
        }

        if "+-*/^%()".contains(c) {
            tokens.push(Token::Op(c));
            i += 1;
            continue;
        }

        if c.is_ascii_digit() || c == '.' {
            let start = i;
            while i < chars.len() && (chars[i].is_ascii_digit() || chars[i] == '.') {
                i += 1;
            }
            let num_str: String = chars[start..i].iter().collect();
            let n: f64 = num_str.parse().map_err(|_| format!("bad number: {num_str}"))?;
            tokens.push(Token::Num(n));
            continue;
        }
        return Err(format!("unexpected character: {c}"));
    }
    Ok(tokens)
}

fn to_postfix(tokens: &[Token]) -> Result<Vec<Token>, String> {
    let mut output = Vec::new();
    let mut ops: Vec<char> = Vec::new();

    for token in tokens {
        match token {
            Token::Num(num) => output.push(Token::Num(*num)),
            Token::Op('(') => ops.push('('),
            Token::Op(')') => {
                while ops.last() != Some(&'(') {
                    let op = ops.pop().ok_or("missing '('")?;
                    output.push(Token::Op(op));
                }
                ops.pop();
            }
            Token::Op(op) => {
                while let Some(&top) = ops.last() {
                    if top == '(' { 
                        break; 
                    } else if (precedence(top) > precedence(*op)) ||
                            ((precedence(top) == precedence(*op)) && (*op != '^')) {
                        output.push(Token::Op(ops.pop().unwrap()));
                    } else {
                        break;
                    }
                }
                ops.push(*op);
            }
        }
    }

    while let Some(op) = ops.pop() {
        if op == '(' {
            return Err(String::from("missing '('"));
        }
        output.push(Token::Op(op));
    }

    Ok(output)
}

fn eval_postfix(tokens: &[Token]) -> Result<f64, String> {
    let mut stack = Vec::new();

    for token in tokens {
        match token {
            Token::Num(num) => stack.push(*num),
            Token::Op(op) => {
                let a = stack.pop().ok_or("not enough operands")?;
                let b = stack.pop().ok_or("not enough operands")?;

                let result  = match op {
                    '+' => b + a,
                    '-' => b - a,
                    '*' => b * a,
                    '/' => b / a,
                    '^' => b.powf(a),
                    '%' => b % a,
                    _ => return Err(format!("unknown operation: '{op}'")),
                };

                stack.push(result);
            }
        }
    }

    if stack.len() == 1 {
        Ok(stack[0])
    } else {
        Err("invalid expression".into())
    }
}

fn precedence(op: char) -> u8 {
    match op {
        '+' | '-' => 1,
        '*' | '/' | '%' => 2,
        '^' => 3,
        '(' | ')' => 0,
        _ => 0,
    }
}

fn main() -> Result<(), String> {
    println!("This is a basic calculator!\n");
    let mut input = String::new();

    println!("Enter your expression:");

    if io::stdin().read_line(&mut input).is_err() {
        return Err(String::from("Could not read input."));
    }

    let tokens = tokenize(&input)?;
    let postfix = to_postfix(&tokens)?;
    let result = eval_postfix(&postfix)?;

    println!("The result of your operation is {result}");
    Ok(())
}
