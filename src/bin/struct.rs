//! In struct, you'll name each piece of data so it's clear what values mean.
//! You don't have to rely on order of the data to specify or access the values of an instance.
//!
//! To define a struct, we enter keyword `struct` and name the entire struct.

#[derive(Debug)]
struct User {
    active: bool,
    username: String, // here we can't use &str because it requires lifetime parameter
    email: String,    // for same reason we can't use &str here
    sign_in_count: u64,
}

// Different type of structs
// tuple structs
struct Color(i32, i32, i32);
struct Point(i32, i32, i32);
// Unit-Like Structs
#[derive(Debug)]
struct AlwaysEqual;

fn main() {
    let mut user1 = User {
        active: true,
        username: String::from("someusername@123"),
        email: String::from("someone@example.com"),
        sign_in_count: 1,
    };

    user1.email = String::from("anotheremail@example.com");

    let user2 = User {
        username: String::from("anothername123"),
        email: String::from("someone@example.com"),
        // active: user1.active,
        // sign_in_count: user1.sign_in_count,
        // we don't need write above code because there is shortcut (an Update syntax `..`)
        ..user1 // this will make all remaining fields in user2 same as user1
    };
    // we can only use user1.active and user1.sign_in_count because it has `copy` trait.
    let user3 = build_user(String::from("shivam@example.com"), String::from("storm"));

    let black = Color(0, 0, 0);
    let origin = Point(0, 0, 0);

    let Point(x, y, z) = origin; // Destructuring of tuple struct
    println!("{x}, {y}, {z}");

    let subject = AlwaysEqual; // In generic types, traits we will discuss about how
    // to define traits and implement them on any type, including Unit-Like struct
    println!("{subject:?}");
    println!(
        "user1 is {}, {}, {}, {}",
        user1.active, user1.username, user1.email, user1.sign_in_count
    );
    println!("user2 is {user2:#?}");
    println!("user3 is {user3:#?}");
    println!("black is {}, {}, {}", black.0, black.1, black.2);
}

fn build_user(email: String, username: String) -> User {
    User {
        active: true,
        username, // we don't need following username: username, because parameter and field has
        // same name this what we call init shorthand
        email, // we don't need following email: email,
        sign_in_count: 1,
    }
}
