//! look at notes in ../../assets/Ownership_01.jpg
//! look at notes in ../../assets/Ownership_02.jpg
//! look at notes in ../../assets/Ownership_03.jpg
//! look at notes in ../../assets/Ownership_04.jpg

fn main() {
    let s = String::from("hello"); // s comes into scope

    takes_ownership(s); // function call and s is taken 
    // here s is no longer valid

    let x = 5; // x comes into scope

    makes_copy(x); // because i32 implements copy traits
    // which means we can still use x here

    // Return value and scope
    let s1 = gives_ownershipe(); // gives_ownershipe moves its return value to s1

    println!("'s1' = {s1}");

    let s2 = String::from("hello"); // s2 comes into scope

    let s3 = takes_and_gives_back(s2); // s2 -> takes_and_gives_back -> s3

    println!("'s3' = {s3}");

    // Some returning function
    let text = String::from("hello");

    let (text, len) = calculate_length(text);

    println!("The length of '{text}' is {len}.");
} // here x,s1,s2 goes out of scope and is dropped. s,s2 was moved, so nothing happens.

fn takes_ownership(some_string: String) {
    println!("{some_string}");
} // here some_string goes out of scope and 'drop' is called. The backing memory is freed.

fn makes_copy(some_integer: i32) {
    println!("{some_integer}");
}

fn gives_ownershipe() -> String {
    // let some_string = String::from("yours");
    //
    // some_string // some_string returned as value
    // Instead of using above code use below direct code to avoid linting error of unnecessary
    // binding
    String::from("yours")
}

fn takes_and_gives_back(a_string: String) -> String {
    // a_string comes into scope

    a_string // a_string returned
}

fn calculate_length(some_text: String) -> (String, usize) {
    let length = some_text.len(); // len() returns the length of a string

    (some_text, length) // here multiple values are returned in form of tuple
}
