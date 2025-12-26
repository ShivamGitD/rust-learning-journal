//! This program tells about variables mutability and shadowing.

///main function
fn main() {
    /* Mutability */

    // "let" is used to declare variables
    // "mut" help to make that variable mutable
    let mut x = 5; // let x = 5; will be treated as immutable
    println!("The value of x is: {x}");

    x = 6; // No error because x is mutable and 6 can be easily assigned to x
    println!("The value of x is: {x}");

    /* Constants */

    // "const" keyword is used instead of "let"
    // "mut" can not be used with "const"
    // Constants may be set only to a constant expression and can be declared in any scope.
    const THREE_HOURS_IN_SECONDS: u32 = 60 * 60 * 3;
    println!("Seconds in 3 Hours are {THREE_HOURS_IN_SECONDS}");

    /* Shadowing */

    // uses "let" againg on same name variable
    // re-declaration of same variable name discard it's previous value
    let x = 5;

    // declaring a new variable with same name as previous
    // on redeclaring it's type can also be changed
    let x = x + 1; // output = 6

    {
        let x = x + 2;
        println!("The value of x in the inner scope is: {x}"); // output = 8
    }

    println!("The value of x in the outer scope is: {x}"); // output = 6

    // In Shadowing we can change variable type
    let spaces = "   ";
    let spaces = spaces.len(); // here length of spaces is stored again in spaces
    println!("Length of spaces is: {spaces}");

    // let mut spaces = "   ";
    // spaces = spaces.len(); Not possible because mutable variable's type can't be changed
}
