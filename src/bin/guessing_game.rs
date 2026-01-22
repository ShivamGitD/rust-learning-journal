//!This file contains a guessing which gives us an overview that how the basic input and
//!output program works in Rust.

// "use" helps to bring the type like "std::io"(which is not in the prelude) into scope explicitly
// "io" input/output library comes from standard library "std"
use std::io;

// "rand" is for random number."Rng" is for random generator number implements methods can be used.
use rand::Rng;

// cmp method compares two values and can be called on anything that can be compared.
use std::cmp::Ordering;

// "fn" declares new function, () -> indicates no parameters, {} -> body of function
/// main function
fn main() {
    //prompt for guessing
    println!("Guess the number!");

    //rand::thread_rng() -> gives particular random number generator.
    //gen_range() -> takes range expression as argument and generate random number within range.
    //1..=100 -> means 100 incleded. [1, 100]
    //1..100 -> means 100 excluded. [1, 100)
    //In general, start..=end -> [start, end]
    //in rand="0.8.5" let secret_number = rand::thread_rng().gen_range(1..=100);
    //in rand="0.9.0" (or higher) thread_rng()->rng() and gen_range()->random_range() are changed
    let secret_number = rand::rng().random_range(0..=100);
    // loop keyword creates infinite loop
    loop {
        // println!("The secret number is: {secret_number}"); // used for testing

        //prompt to take input from user
        println!("Please input your guess.");

        // "let" is used create a variable
        // "mut" is used make that variable mutable means it's value can be changed or modified
        // "guess" -> variable name
        // String::new(), a function that returns a new instance of a String.
        // "String" -> growable library, UTF-8 encoded bit of text.
        // new() -> creates a new, empty string(whatever you want).
        let mut guess = String::new();

        // if "io" is not imported at first- this can be used std::io::stdin()
        // stdin() is used to handle standard input
        // read_line function is called to take user input
        // "&mut guess" is a passing argument to read_line for storing user input which is string.
        // "read_line" also returns a "Result" (an enumeration value).it's variants -> Ok and Err.
        // "expect" helps us to tell us given message on crashing(Err).
        io::stdin()
            .read_line(&mut guess)
            .expect("Failed to read line");

        //string to integer conversion
        //trim() -> eliminate whitespaces or \n or \n\r.
        //parse() -> used to convert a string(logical characters) to another type(here in number).
        // ":" helps to annotate variable type(like u32).
        // expect("msg") helps us for error because parse also returns "Result" like read_line.
        //let guess: u32 = guess.trim().parse().expect("Please type a number!");
        //But to ignore non-number user-input we modify error handling
        let guess: u32 = match guess.trim().parse() {
            Ok(num) => num, //if parse return number
            Err(_) => {
                // if parse return does not return number
                println!("Please choose a valid number");
                continue;
            }
        };

        // {} -> placeholder inside a string holds the value of "guess" variable.
        println!("You guessed: {guess}");

        // Ordering(enum) -> consist three variants Less, Greater and Equal.
        // match takes value and compares it against several possibilites(arms).
        // here guess is compared from secret_number with all of it's arm.
        // Arm -> The combination of the Pattern(the condition) and the Code with condition.
        match guess.cmp(&secret_number) {
            Ordering::Less => println!("Too small!"), // this is a complete arm(1).
            Ordering::Greater => println!("Too big!"), // arm(2)
            Ordering::Equal => {
                println!("You win!");
                break; // to quit from loop use "break" keyword
            } // arm(3)
        }
    }
}
