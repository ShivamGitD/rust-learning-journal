//! The `if let` syntax lets you combine if and let into less verbose way to handle values
//! that match one pattern while ignoring the rest.
//! Consider the following program.

#![allow(clippy::manual_map)] // This line is added to remove editorial clippy error
#[derive(Debug)]
enum UsState {
    Alabama,
    Alaska,
    // --snip--
}

#[allow(clippy::manual_map)] // This line is added to remove editorial clippy error
#[derive(Debug)]
enum Coin {
    Penny,
    // Nickel,
    // Dime,
    Quarter(UsState),
}

// Staying on the "Happy Path" with let...else
// The common pattern is to perform some computation when a value is present
// and return to a default value otherwise.
// With a UsState value, if we wanted to say how old the state on the quarter was,
// We might introduce a method on UsState to check the age of a state.
impl UsState {
    fn existed_in(&self, year: u16) -> bool {
        match self {
            UsState::Alabama => year >= 1819,
            UsState::Alaska => year >= 1959,
        }
    }
}
// then we might use `if let` to match the type of coin, introducing a state variable within the
// body of the condition, as below
// fn describe_state_quarter(coin: Coin) -> Option<String> {
//     if let Coin::Quarter(state) = coin {
//         if state.existed_in(1900) {
//             Some(format!("{state:?} is pretty old, for America"))
//         } else {
//             Some(format!("{state:?} is relatively new."))
//         }
//     } else {
//         None
//     }
// }
// We could also take advantage of the fact that expression produce a value either to produce
// the state from `if let` or to return early.
// fn describe_state_quarter(coin: Coin) -> Option<String> {
//     let state = if let Coin::Quarter(state) = coin {
//         state
//     } else {
//         return None;
//     };
//
//     if state.existed_in(1900) {
//         Some(format!("{state:?} is pretty old, for America"))
//     } else {
//         Some(format!("{state:?} is relatively new."))
//     }
// }
// To make this common pattern nicer to express rust has `let..else`.
// The `let..else` syntax takes a pattern on the left side and expression on the right side.
// It doesn't have `if`, it only has `else`
fn describe_state_quarter(coin: Coin) -> Option<String> {
    let Coin::Quarter(state) = coin else {
        return None;
    };

    if state.existed_in(1990) {
        Some(format!("{state:?} is pretty old, for America"))
    } else {
        Some(format!("{state:?} is relatively new."))
    }
}

fn main() {
    let config_max = Some(3u8);
    // match config_max {
    //     Some(max) => println!("The maximum is configured to be (max)"),
    //     _ => (), // This one is annoying boilerplate code when we only needed Some(max) not other arms
    // }

    // shorter way using if let
    // `if let` takes pattern and an expression separated by an equal sign and works same as `match`.
    // In this case the pattern in Some(max), and max bind the value inside Some.
    // The code in the if let block only runs if the value matches the pattern.
    if let Some(max) = config_max {
        println!("The maximum is configured to be {max}.");
    }
    // In if let you only loose exhaustive checking match that enforces
    // that you're not forgetting to handle any cases.

    // We can include `else` with an `if let`.
    // The block of code that goes with `else` is the same as `_` in match.
    // For example
    // If we wanted to count all non-quarter coins we see while also announcing the states of the
    // quarters, like previous coin enum definition, we could do that with a match expression,
    // let coin = Coin::Quarter(UsState::Alaska);
    let mut count = 0;
    // match coin {
    //     Coin::Quarter(state) => println!("State quarter from {state:?}"),
    //     _ => {}
    // }
    // or we could use `if let` and `else` expression, like this:
    let coin = Coin::Quarter(UsState::Alabama);
    let another_coin = Coin::Penny;
    if let Coin::Quarter(state) = coin {
        println!("State quarters from {state:?} and {another_coin:?}");
    } else {
        count += 1;
        println!("The value of count is {count}");
    }

    println!(
        "{:?}",
        describe_state_quarter(Coin::Quarter(UsState::Alaska))
    );
}
