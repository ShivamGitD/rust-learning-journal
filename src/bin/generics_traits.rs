//! # Topic: Combining Generics & Traits
//! **Date:** 2026-04-03
//! **Concept Difficulty:** 3
//!
//! ## Summary
//! A raw generic `<T>` is too vague. If we want to compare items in a list
//! to find the largest one, we must guarantee to the compiler that the type `T`
//! actually supports the `>` (greater than) operator.
//! We do this by restricting `T` to only types that implement the `PartialOrd` trait.
//!
//! ## Key Rules
//! 1. **`PartialOrd`:** The standard library trait that enables `<`, `>`, `<=`, and `>=`.
//! 2. **Returning References:** To avoid ownership headaches (like trying to move
//!    a `String` out of a Vector without permission), our function will return
//!    a *reference* (`&T`) to the largest item, rather than taking ownership of it.
//!
//! ## Mental Model
//! > *Imagine a bouncer at the `largest()` function door. The sign says:
//! > "ANY type may enter, BUT you must show your `PartialOrd` VIP pass."*

// ==========================================
// THE MAGIC FUNCTION
// ==========================================

// EXPLAIN:
// 1. `<T: std::cmp::PartialOrd>` is the Trait Bound.
// 2. `list: &[T]` means we take a slice of any type T.
// 3. `-> &T` means we return a reference to one of those items.
fn largest<T: std::cmp::PartialOrd>(list: &[T]) -> &T {
    // NOTE: We start by assuming the first item is the largest.
    let mut largest = &list[0];

    // NOTE: We iterate through the rest of the list.
    for item in list {
        // EXPLAIN: This `>` symbol is ONLY allowed because we added
        // the `PartialOrd` trait bound above! Without it, this line crashes.
        if item > largest {
            largest = item;
        }
    }

    // Return the reference to the largest item
    largest
}

fn main() {
    // ---------------------------------------------------------
    // TEST 1: Integers (i32 implements PartialOrd natively)
    // ---------------------------------------------------------
    let number_list = vec![34, 50, 25, 100, 65];

    // NOTE: We pass a reference to the vector (`&number_list`)
    // which automatically coerces into a slice (`&[i32]`).
    let result = largest(&number_list);
    println!("The largest number is {}", result);

    // ---------------------------------------------------------
    // TEST 2: Characters (char implements PartialOrd natively)
    // ---------------------------------------------------------
    let char_list = vec!['y', 'm', 'a', 'q'];

    let result = largest(&char_list);
    println!("The largest char is {}", result);

    // ---------------------------------------------------------
    // TEST 3: What fails?
    // ---------------------------------------------------------
    /*
    struct Point { x: i32, y: i32 }
    let p_list = vec![Point { x: 0, y: 0 }, Point { x: 1, y: 1 }];

    // let result = largest(&p_list);

    // UNCOMMENT ABOVE to see the bouncer reject it:
    // ERROR: "the trait bound `Point: PartialOrd` is not satisfied"
    // Because we haven't taught Rust how to know which Point is "bigger".
    */
}
