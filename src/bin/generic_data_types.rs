//! # Topic: Generic Data Types
//! **Date:** 2026-04-03
//! **Concept Difficulty:** 3
//!
//! ## Summary
//! Generics allow us to write code that works with multiple data types without
//! duplicating the logic. Instead of writing `largest_i32` and `largest_char`
//! functions separately, we write one `largest<T>` function where `T` acts as a
//! placeholder for any type.
//!
//! ## Key Rules
//! 1. **Syntax:** Use `<T>` after the function, struct, or enum name to declare a generic type parameter.
//! 2. **Multiple Types:** You can use multiple generic types like `<T, U>` if you need different placeholders.
//! 3. **Performance (The Best Part):** Rust uses **Monomorphization** at compile time.
//!    This means Rust reads your generic code, figures out which specific types you actually
//!    used (like `i32` and `f64`), and generates specific copies of the code for those types.
//!    Because of this, **generics have zero runtime cost.**
//!
//! ## Mental Model
//! > *See Notebook Page [GEN-01] for the Monomorphization diagram.*
//! > *(Draw a single `fn largest<T>` splitting into `fn largest_i32` and `fn largest_char` during the "Compile Time" step).*

#![allow(dead_code)]
#![allow(unused_variables)]

// ==========================================
// 1. GENERIC STRUCTS
// ==========================================

/// A Point where both x and y MUST be the exact same type.
/// Because we only declared `<T>`, both fields must match.
struct PointSame<T> {
    x: T,
    y: T,
}

/// A Point where x and y CAN be different types.
/// We declare two placeholders: `<T, U>`.
struct PointMixed<T, U> {
    x: T,
    y: U,
}

// ==========================================
// 2. GENERIC METHODS
// ==========================================

// EXPLAIN: We must declare `<T>` right after `impl` to tell Rust that `T`
// is a generic placeholder, not a concrete struct named "T".
impl<T> PointSame<T> {
    /// Returns a reference to the x coordinate, no matter what type it is.
    fn x(&self) -> &T {
        &self.x
    }
}

// EXPLAIN: We can also write methods that ONLY apply to a specific concrete type!
// Notice there is no `<T>` after `impl` here.
impl PointSame<f32> {
    /// This method is ONLY available if you create a PointSame using f32s.
    /// An i32 point cannot use this method.
    fn distance_from_origin(&self) -> f32 {
        (self.x.powi(2) + self.y.powi(2)).sqrt()
    }
}

// ==========================================
// 3. GENERIC ENUMS
// ==========================================

// EXPLAIN: You have already been using generic enums without realizing it!
// This is how the standard library defines Option and Result:

/*
enum Option<T> {
    Some(T),
    None,
}

enum Result<T, E> {
    Ok(T),
    Err(E),
}
*/

fn main() {
    // ---------------------------------------------------------
    // TEST 1: Structs with matching types
    // ---------------------------------------------------------

    // EXPLAIN: Rust infers that `T` is `i32` here.
    let integer_point = PointSame { x: 5, y: 10 };

    // EXPLAIN: Rust infers `T` is `f64` here.
    let float_point = PointSame { x: 1.0, y: 4.0 };

    // let wont_work = PointSame { x: 5, y: 4.0 };
    // UNCOMMENT ABOVE to see: "expected integer, found floating-point number"
    // Because we used PointSame<T>, x and y must match!

    // ---------------------------------------------------------
    // TEST 2: Structs with mixed types
    // ---------------------------------------------------------

    // EXPLAIN: PointMixed allows different types (T = i32, U = f64)
    let mixed_point = PointMixed { x: 5, y: 4.0 };

    // ---------------------------------------------------------
    // TEST 3: Calling Methods
    // ---------------------------------------------------------

    println!("integer_point.x = {}", integer_point.x());

    // NOTE: The `largest` function example from the book is deliberately left out here.
    // To actually write a function that compares generic values, you have to tell Rust
    // that the generic type is capable of being compared. That requires "Traits",
    // which is in Traits Topic!
}
