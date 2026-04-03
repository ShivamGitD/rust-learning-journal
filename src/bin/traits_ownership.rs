//! # Topic: Traits & Ownership (`impl Trait` vs `&impl Trait`)
//! **Date:** 2026-04-04
//! **Concept Difficulty:** 2
//!
//! ## Summary
//! The `&` symbol has nothing to do with Traits! It is just Rust's standard
//! ownership model at work. `impl Trait` simply acts as a placeholder for a type.
//! Just like you must choose between passing a `String` (taking ownership) or
//! a `&String` (borrowing), you must make the same choice for your trait parameters.
//!
//! ## Key Rules
//! 1. **`&impl Trait` (Borrowing):** Use this when your function only needs to
//!    *read* the data (like printing a summary). The caller keeps ownership.
//! 2. **`impl Trait` (Taking Ownership):** Use this when your function needs to
//!    *consume* the data, or when dealing with "Unit Structs" (structs with zero
//!    data fields) where moving them has no memory cost.
//!
//! ## The "Under the Hood" Translation
//! Rust "desugars" (translates) your code before compiling:
//! * `fn func(x: impl Trait)`  --> `fn func<T: Trait>(x: T)`   (Moves the value)
//! * `fn func(x: &impl Trait)` --> `fn func<T: Trait>(x: &T)`  (Borrows the value)

#![allow(dead_code)]

// ==========================================
// 1. THE TRAIT AND STRUCTS
// ==========================================

trait Identify {
    fn get_name(&self) -> String;
}

// A standard struct holding data on the Heap (String)
struct Player {
    name: String,
}

// A Unit Struct holding NO data (0 bytes of memory)
struct SystemAdmin;

impl Identify for Player {
    fn get_name(&self) -> String {
        self.name.clone()
    }
}

impl Identify for SystemAdmin {
    fn get_name(&self) -> String {
        String::from("ROOT_ADMIN")
    }
}

// ==========================================
// 2. THE FUNCTIONS
// ==========================================

// EXPLAIN: Takes Ownership.
// If you pass a Player here, it will be destroyed at the end of this function.
fn take_ownership_and_print(item: impl Identify) {
    println!("Taking ownership of: {}", item.get_name());
    // `item` is dropped (destroyed) right here!
}

// EXPLAIN: Borrows the value.
// The caller retains ownership and can use the variable again.
fn borrow_and_print(item: &impl Identify) {
    println!("Just borrowing: {}", item.get_name());
    // We only drop the reference here. The actual data lives on.
}

fn main() {
    let my_player = Player {
        name: String::from("Shivam"),
    };
    let my_admin = SystemAdmin;

    // ---------------------------------------------------------
    // TEST 1: Borrowing (The safe, common way)
    // ---------------------------------------------------------

    // We pass a reference `&`.
    borrow_and_print(&my_player);

    // EXPLAIN: Because we only borrowed it, we can still use it!
    println!("I still own the player: {}", my_player.name);

    // ---------------------------------------------------------
    // TEST 2: Taking Ownership (The "Destructive" way)
    // ---------------------------------------------------------

    // We pass the actual value (no ampersand).
    take_ownership_and_print(my_player);

    // let error = my_player.name;
    // UNCOMMENT ABOVE to see: "value borrowed here after move"
    // We gave ownership to the function, so my_player is gone forever.

    // ---------------------------------------------------------
    // TEST 3: Taking Ownership of Unit Structs (The Rustlings Way)
    // ---------------------------------------------------------

    // EXPLAIN: SystemAdmin has no fields. It takes up 0 bytes.
    // Moving it into the function is completely free, which is why
    // the Rustlings exercise wrote their functions this way.
    take_ownership_and_print(my_admin);
}
