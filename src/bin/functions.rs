//! This program will give function overview
//!
//! Function or Expression do not include ending semicolon otherwise they will become statements.

///main function
fn main() {
    println!("Hello, world!");

    another_function(); // function calling

    parameter_function(8);

    // this is expression which do not include ending semicolon
    let y = {
        let x = 3;
        x + 1 // ; is not used on returning value
    };

    println!("The value of y is: {y}");

    let x = five();
    println!("The value of x is: {x}");
}

// `fn` is used to define function
fn another_function() {
    println!("Another function");
}

// here x of type i32 is passed as parameter
fn parameter_function(x: i32) {
    println!("The value of x is: {x}");
}

// returning value function
fn five() -> i32 {
    5 // no ending semicolon
}
