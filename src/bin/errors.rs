//! Rust requires we to acknowledge the possibility of an error and
//! take some action before we code compile.
//! This requirement makes we program more robust by ensuring that
//! we'll discover errors and handle them approprietly before deploying we code to production!
//!
//! Rust groups errors into two major categories: recoverable and unrecoverable errors.
//!
//! Recoverable errors - Such as a file not found, we most likely just want to report the problem
//! to the user and retry the operation.
//! Unrecoverable errors - These are always symptoms of bugs, such as trying to access the location
//! beyond the end of an error, and so we want to immediately stop the program.
//!
//! Rust doesn't has exceptions like other programming languages. To handle these errors, it has
//! the type `Result<T, E>` for recoverable errors and `panic!` macro that stops execution
//! when the program encounters the unrecoverable error.

//! Unrecoverable Error-
//! fn main() {
//!     panic!("crash and burn");
//! }
//! $ cargo run
//!    Compiling panic v0.1.0 (file:///projects/panic)
//!     Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.25s
//!      Running `target/debug/panic`
//!
//! thread 'main' panicked at src/main.rs:2:5:
//! crash and burn
//! note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace

//! The call to panic! causes the error message contained in the last two lines.
//! The first line shows our panic message and the place in our source code where the panic occurred:
//! src/main.rs:2:5 indicates that it’s the second line, fifth character of our src/main.rs file.

//! We can use the backtrace of the functions the panic! call came from to figure out the part of our code that is causing the problem.
//! To understand how to use a panic! backtrace, let’s look at another example and see what it’s like when a panic! call comes from a library because of a bug in our code instead of from our code calling the macro directly.
//! fn main() {
//!     let v = vec![1, 2, 3];
//!
//!     v[99];
//! }
//! $ RUST_BACKTRACE=1 cargo run
//! thread 'main' panicked at src/main.rs::6:
//! index out of bounds: the len is 3 but the index is 99
//! stack backtrace:
//!    0: rust_begin_unwind
//!              at /rustc/4d91de4e48198da2e33413efdcd9cd2cc0c46688/library/std/src/panicking.rs:692:5
//!    1: core::panicking::panic_fmt
//!              at /rustc/4d91de4e48198da2e33413efdcd9cd2cc0c46688/library/core/src/panicking.rs:75:14
//!    2: core::panicking::panic_bounds_check
//!              at /rustc/4d91de4e48198da2e33413efdcd9cd2cc0c46688/library/core/src/panicking.rs:273:5
//!    3: <usize as core::slice::index::SliceIndex<[T]>>::index
//!              at file:///home/.rustup/toolchains/1.85/lib/rustlib/src/rust/library/core/src/slice/index.rs:274:10
//!    4: core::slice::index::<impl core::ops::index::Index<I> for [T]>::index
//!              at file:///home/.rustup/toolchains/1.85/lib/rustlib/src/rust/library/core/src/slice/index.rs:16:9
//!    5: <alloc::vec::Vec<T,A> as core::ops::index::Index<I>>::index
//!              at file:///home/.rustup/toolchains/1.85/lib/rustlib/src/rust/library/alloc/src/vec/mod.rs:3361:9
//!    6: panic::main
//!              at ./src/main.rs:4:6
//!    7: core::ops::function::FnOnce::call_once
//!              at file:///home/.rustup/toolchains/1.85/lib/rustlib/src/rust/library/core/src/ops/function.rs:250:5
//! note: Some details are omitted, run with `RUST_BACKTRACE=full` for a verbose backtrace.

//! Recoverable errors with Result
//! The Result enum is defined as having two variants, Ok and Err, as follows:
//! enum Result<T, E> {
//!     Ok(T),
//!     Err(E),
//! }
//! we need to know right now is that T represents the type of the value that will be returned in a success case within the Ok variant,
//! and E represents the type of the error that will be returned in a failure case within the Err variant.
//! Because Result has these generic type parameters,
//! we can use the Result type and the functions defined on it in many different situations where the success value and error value we want to return may differ.

// use std::fs::File;

// The enum io::ErrorKind is provided by the standard library and has variants representing the different kinds of errors that might result from an io operation.
// use std::io::{self, Read, ErrorKind};

fn main() {
    // let greeting_file_result = File::open("hello.txt");

    // The return type of File::open is a Result<T, E>.
    // The generic parameter T has been filled in by the implementation of File::open with the type of the success value, std::fs::File, which is a file handle.
    // The type of E used in the error value is std::io::Error.
    // This return type means the call to File::open might succeed and return a file handle that we can read from or write to.
    // The function call also might fail: For example, the file might not exist, or we might not have permission to access the file.
    // The File::open function needs to have a way to tell us whether it succeeded or failed and at the same time give us either the file handle or error information.
    // This information is exactly what the Result enum conveys.

    // one way to handle the Result using a basic tool, the match expression.
    // let greeting_file = match greeting_file_result {
    //     Ok(file) => file,
    //     Err(error) => panic!("Problem opening the file: {error:?}"),
    // };

    //     Ok(file) => file,
    //     Err(error) => match error.kind() {
    //         ErrorKind::NotFound => match File::create("hello.txt") {
    //             Ok(fc) => fc,
    //             Err(e) => panic!("Problem creating the file: {e:?}"),
    //         },
    //         _ => {
    //             panic!("Problem opening the file: {error:?}");
    //         }
    //     },
    // };

    // That’s a lot of match! The match expression is very useful but also very much a primitive.
    // we’ll learn about closures, which are used with many of the methods defined on Result<T, E>.
    // These methods can be more concise than using match when handling Result<T, E> values in we code.
    // let greeting_file = File::open("hello.txt").unwrap_or_else(|error| {
    //     if error.kind() == ErrorKind::NotFound {
    //         File::create("hello.txt").unwrap_or_else(|error| {
    //             panic!("Problem creating the file: {error:?}");
    //         })
    //     } else {
    //         panic!("Problem opening the file: {error:?}");
    //     }
    // });

    // Using match works well enough, but it can be a bit verbose and doesn’t always communicate intent well.
    // If the Result value is the Ok variant, `unwrap` will return the value inside the Ok.
    // If the Result is the Err variant, `unwrap` will call the panic! macro for us. Here is an example of unwrap in action:
    // fn main() {
    // let greeting_file = File::open("hello.txt").unwrap();
    // On running the above line
    // thread 'main' panicked at src/main.rs:4:49:
    // called `Result::unwrap()` on an `Err` value: Os { code: 2, kind: NotFound, message: "No such file or directory" }

    // Similarly, `the expect` method lets us also choose the panic! error message.
    // Using expect instead of unwrap and providing good error messages can convey we intent and make tracking down the source of a panic easier.
    // The syntax of expect looks like this:
    // let greeting_file = File::open("hello.txt")
    //     .expect("hello.txt should be included in this project");
    // output of the above line:
    // thread 'main' panicked at src/main.rs:5:10:
    // hello.txt should be included in this project: Os { code: 2, kind: NotFound, message: "No such file or directory" }
}

// Propagating Errors -
// When a function's implementation calls something that might fall, instead of handling the error
// whithin the function itself, we can return the error to the calling code so that it can decide what to do.
// This is known as propagating error and gives more control to calling mode, where there might
// be more information or logic that dictates how the error should be handled than what we
// have available in the context of we code.
// For example below line of code shows a function that reads a username from a file. If the
// file doesn't exist or can't be read, this function will return those errors to code that called
// the function.
// use std::fs::File;
// use std::io::{self, Read};
// fn read_username_from_file() -> Result<String, io::Error> {
//     let username_file_result = File::open("hello.txt");
//
//     let mut username_file = match username_file_result {
//         Ok(file) => file,
//         Err(e) => return Err(e),
//     };
//
//     let mut username = String::new();
//
//     match username_file.read_to_string(&mut username) {
//         Ok(_) => Ok(username),
//         Err(e) => Err(e),
//     }
// }
// Result<String, io::Error>. This means the function is returning a value of the type Result<T, E>,
// where the generic parameter T has been filled in with the concrete type String and the generic type E has been filled in with the concrete type io::Error.
// On succeeding this function returns Ok value that holds a String otherwise returns Err value
// that holds instance of io::Error

// The ? Operator Shortcut
// use std::fs::File;
// use std::io::{self, Read};
// fn read_username_from_file() -> Result<String, io::Error> {
//     // let mut username_file = File::open("hello.txt");
//     let mut username = String::new();
//     // username_file.read_to_string(&mut username)?;
//
//     File::open("hello.txt")?.read_to_string(&mut username);
//     // Instead of creating a variable username_file, we’ve chained the call to read_to_string directly onto the result of File::open("hello.txt")?.
//
//     Ok(username)
// }
// The ? operator eliminates a lot of boilerplate and makes this function’s implementation simpler.
// We could even shorten this code further by chaining method calls immediately after the ?, as shown above(without commented code).

// Below shows a way to make this even shorter using fs::read_to_string.
// use std::fs;
// use std::io;
// fn read_username_from_file() -> Result<String, io::Error> {
//     fs::read_to_string("hello.txt")
// }
// Reading a file into a string is a fairly common operation,
// so the standard library provides the convenient fs::read_to_string function that opens the file,
// creates a new String, reads the contents of the file, puts the contents into that String, and returns it.
// Note - Of course, using fs::read_to_string doesn’t give us the opportunity to explain all the error handling, so we did it the longer way first.

// Where to use the ? Operator
// The ? operator can only be used in functions whose return type is compatible with the value the ? is used on.
// This is because the ? operator is defined to perform an early return of a value out of the function.
//
// For Example below code is not compatible with ? opeartor and will show error.
// use std::fs::File;
// fn main() {
//     let greeting_file = File::open("hello.txt")?;
// }
// This code opens a file, which might fail.
// The ? operator follows the Result value returned by File::open,
// but this main function has the return type of (), not Result.
//
// On compilation it will show this:
// $ cargo run
//    Compiling error-handling v0.1.0 (file:///projects/error-handling)
// error[E0277]: the `?` operator can only be used in a function that returns `Result` or `Option` (or another type that implements `FromResidual`)
//  --> src/main.rs:4:48
//   |
// 3 | fn main() {
//   | --------- this function should return `Result` or `Option` to accept `?`
// 4 |     let greeting_file = File::open("hello.txt")?;
//   |                                                ^ cannot use the `?` operator in a function that returns `()`
//   |
// help: consider adding return type
//   |
// 3 ~ fn main() -> Result<(), Box<dyn std::error::Error>> {
// 4 |     let greeting_file = File::open("hello.txt")?;
// 5 +     Ok(())
//   |
//
// For more information about this error, try `rustc --explain E0277`.
// error: could not compile `error-handling` (bin "error-handling") due to 1 previous error
//
// This error points out that we’re only allowed to use the ? operator in a function that returns Result,
// Option, or another type that implements FromResidual.
// To fix the error, we have two choices.
// One choice is to change the return type of we function to be compatible with the value we’re using the ? operator on as long as we have no restrictions preventing that.
// The other choice is to use a match or one of the Result<T, E> methods to handle the Result<T, E> in whatever way is appropriate.

// Below code is an example of a function that finds the last character of the first line in the given text.
// fn last_char_of_first_line(text: &str) -> Option<char> {
//     text.lines().next()?.chars().last()
// }

// main can also return a Result<(), E>.
// Below: the code from above, but I’ve changed the return type of main to be Result<(),
// Box<dyn Error>> and added a return value Ok(()) to the end.
// This code will now compile.
// use std::error::Error;
// use std::fs::File;
// fn main() -> Result<(), Box<dyn Error>> {
//     let greeting_file = File::open("hello.txt")?;
//     Ok(())
// }

// To panic! or Not to panic!
// If we choose to return a Result value, we give the calling code options, means handling the
// recovering and desired error outputs.
//
// In situations such as examples, prototype code, and tests, it’s more appropriate to write code that panics instead of returning a Result.

// When we Have More Information Than the Compiler
// If we can ensure by manually inspecting the code that we’ll never have an Err variant,
// it’s perfectly acceptable to call expect and document the reason we think we’ll never have an Err variant in the argument text.
// Here’s an example:
// use std::net::IpAddr;
// let home: IpAddr = "127.0.0.1"
//     .parse()
//     .expect("Hardcoded IP address should be valid");

// Guidelines for Error Handling
// The bad state is something that is unexpected,
// as opposed to something that will likely happen occasionally,
// like a user entering data in the wrong format.
//
// we code after this point needs to rely on not being in this bad state,
// rather than checking for the problem at every step.
//
// There’s not a good way to encode this information in the types we use.
