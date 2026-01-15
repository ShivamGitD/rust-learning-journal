//! Rust has an extremely powerful control flow construct called `match`
//! that allows you to compare a value agains a series of patterns and
//! then execute which pattern matches.
//! The power of match comes from the expressiveness of the patterns and the fact that the compiler
//! confirms that all possible cases are handled.

//! 1.
//! Below is an example of coin sorter machine.
// enum Coin {
//     Penny,
//     Nickel,
//     Dime,
//     Quarter,
// }

// In match an arm condition evaluate value in any type not just boolean like if-else
// fn value_in_cents(coin: Coin) -> u8 {
//     // In below match, value of coin is matched with each arm's pattern
//     // We can also use braces for multiple statments for each arm's value(code).
//     match coin {
//         Coin::Penny => 1, // first arm (Pattern(Coin::Penny) => running code (here 1 is returning value.))
//         Coin::Nickel => 5,
//         Coin::Dime => 10,
//         Coin::Quarter => 25,
//     }
// }

// Patterns That Bind to Values
// The US minted quarter with different designes for each of the 50 states on one side.
// Lets change quarter variant to include a UsState value stored inside it,
#[derive(Debug)]
enum UsState {
    // Alabama,
    Alaska,
    // --snip--
}

#[derive(Debug)]
enum Coin {
    Penny,
    Nickel,
    Dime,
    Quarter(UsState),
}

// 2.
// Now we can add a variable called state in match expression
// fn value_in_cents(coin: Coin) -> u8 {
//     match coin {
//         Coin::Penny => 1,
//         Coin::Nickel => 5,
//         Coin::Dime => 10,
//         Coin::Quarter(state) => {
//             println!("State quarter from {state:?}!");
//             25
//         }
//     }
// }

// 3.
// The below function will recieve array's value(doesn't follow copy trait) reference
fn array_value_coins(coin: &Coin) -> (&str, u8) {
    match coin {
        Coin::Penny => ("Penny", 1),
        Coin::Nickel => ("Nickel", 5),
        Coin::Dime => ("Dime", 10),
        Coin::Quarter(state) => {
            println!("Quarter is from state {state:?}!");
            ("Quarter", 25)
        }
    }
}

// 4. The Option<T> match Pattern
// In previous, we wanted to get the inner `T` value out of the `Some` case when using `Option<T>`
// We can also use Option<T> with match
// Here we'll compare the variants of Option<T> instead of comparing coins
#[allow(clippy::manual_map)] // This line is added to remove editorial clippy error of manual
// `Option::map` implementation
fn plus_one(x: Option<i32>) -> Option<i32> {
    match x {
        // If we remove below line(None) the code will give error because the arms must cover all possiblities
        None => None,
        Some(i) => Some(i + 1), // here Some(5) matches because of same variant
    }
}

// 5. Catch_All Patterns and _Placeholder
// Using enums, we can also take special actions for a few particular values, but for all other values take one default action.
// Imagine we’re implementing a game where, if you roll a 3 on a dice roll, your player doesn’t move but instead gets a fancy new hat.
// If you roll a 7, your player loses a fancy hat. For all other values, your player moves that number of spaces on the game board.
// Here’s a match that implements that logic, with the result of the dice roll hardcoded rather than a random value,
// and all other logic represented by functions without bodies because actually implementing them is out of scope for this example:
fn add_fancy_hat() {}
fn remove_fancy_hat() {}
fn move_player(num_spaces: u8) {
    println!("num_spaces are {}", num_spaces);
}
// 6.
fn reroll() {}

fn main() {
    // 2.
    // let coin = Coin::Quarter(UsState::Alaska);
    // let value = value_in_cents(coin);
    // println!("The value of coin is {value}.");

    // 3. Remaining coins value extraction using array and array_value_coins function
    let coins: [Coin; 4] = [
        Coin::Penny,
        Coin::Nickel,
        Coin::Dime,
        Coin::Quarter(UsState::Alaska),
    ];
    for each_coin in coins {
        let (current_coin, current_value) = array_value_coins(&each_coin);
        println!("The value of {} is {}.", current_coin, current_value);
    }

    // 4.
    let five: Option<i32> = Some(5);
    let six: Option<i32> = plus_one(five);
    let none: Option<i32> = plus_one(None);
    println!(
        "The value of six is {:?} and the value of none is {:?}",
        six, none
    );

    // 5.
    // This code compiles, even though we haven’t listed all the possible values a u8 can have,
    // because the last pattern will match all values not specifically listed.
    // This catch-all pattern meets the requirement that match must be exhaustive.
    let dice_roll = 9;
    match dice_roll {
        3 => add_fancy_hat(),
        7 => remove_fancy_hat(),
        other => move_player(other),
    }

    // 6.
    // Rust also has a pattern we can use when we want a catch-all but don’t want to use the value in the catch-all pattern:
    // _ is a special pattern that matches any value and does not bind to that value.
    // This tells Rust we aren’t going to use the value, so Rust won’t warn us about an unused variable.
    // Let’s change the rules of the game:
    // Now, if you roll anything other than a 3 or a 7, you must roll again. We no longer need to use the catch-all value,
    // so we can change our code to use _ instead of the variable named other:
    match dice_roll {
        3 => add_fancy_hat(),
        7 => remove_fancy_hat(),
        _ => reroll(), // or _ => (), if you roll anything other than 3 or 7 nothing else happens.
    }
}
