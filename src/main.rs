use std::io;

//Calculator - add, sub, mul, div, square root
fn add(a: u32, b: u32) -> u32 {
    a + b
}
fn sub(a: u32, b: u32) -> u32 {
    if a > b {
        return a - b;
    }
    return b - a;
}

fn div(a: u32, b: u32) -> f64 {
    (a as f64) / (b as f64)
}

fn mul(a: u32, b: u32) -> u32 {
    a * b
}

fn square_root(a: u32) -> f64 {
    (a as f64).sqrt()
}

fn main() {
    let mut input_one = String::new();
    println!("Enter your first number");
    io::stdin()
        .read_line(&mut input_one)
        .expect("Not valid input");

    let num_one: u32 = input_one.trim().parse().expect("Not a valid number");

    let mut input_two = String::new();
    println!("Enter your second number");
    io::stdin()
        .read_line(&mut input_two)
        .expect("Not valid input");

    let num_two: u32 = input_two.trim().parse().expect("Not a valid number");

    println!("The addition result is {}", add(num_one, num_two));
    println!("The subtraction result is {}", sub(num_one, num_two));
    println!("The multiplication result is {}", mul(num_one, num_two));
    println!("The division result is {}", div(num_one, num_two));
    println!("The square root of num_one is {}", square_root(num_one));
    println!("The square root of num_two is {}", square_root(num_two));
}
