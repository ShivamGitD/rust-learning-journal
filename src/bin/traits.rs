//! # Topic: Traits (Defining Shared Behavior)
//! **Date:** 2026-04-03
//! **Concept Difficulty:** 4
//!
//! ## Summary
//! Generics (`<T>`) let us accept *any* type, but sometimes we don't want *any* type.
//! We only want types that can do specific things (like "can be printed" or "can be compared").
//! A **Trait** is Rust's version of an "Interface". It is a strict contract that says:
//! "If a struct wants to have this trait, it MUST implement these specific methods."
//!
//! ## Key Rules
//! 1. **The Contract:** A trait defines method signatures (the inputs/outputs), but usually leaves the body `{}` empty.
//! 2. **The Implementation:** A struct implements the trait by providing the actual code for those methods.
//! 3. **The Orphan Rule:** You can only implement a trait on a type if *either* the trait *or* the type is local to your crate. (You can't implement Rust's `Display` trait on Rust's `Vec` type because you don't own either of them).
//!
//! ## Mental Model
//! > *See assets [TRT-01] for the "Trait Bounds Contract" diagram.*

#![allow(dead_code)]
#![allow(unused_variables)]

// ==========================================
// 1. DEFINING A TRAIT
// ==========================================

/// We define the "Contract".
/// Any type that implements `Summary` MUST have a `summarize` method.
pub trait Summary {
    // EXPLAIN: Notice there is no `{}` body here. Just a semicolon.
    // The struct implementing this will provide the body.
    fn summarize(&self) -> String;

    // EXPLAIN: Traits CAN have default implementations.
    // If a struct doesn't provide its own `summarize_author`, it gets this one for free.
    fn summarize_author(&self) -> String {
        String::from("(Read more from this author...)")
    }
}

// ==========================================
// 2. THE STRUCTS (Our Data)
// ==========================================

pub struct NewsArticle {
    pub headline: String,
    pub location: String,
    pub author: String,
    pub content: String,
}

pub struct Tweet {
    pub username: String,
    pub content: String,
    pub reply: bool,
    pub retweet: bool,
}

// ==========================================
// 3. IMPLEMENTING THE TRAIT
// ==========================================

// EXPLAIN: The syntax is `impl [Trait] for [Struct]`
impl Summary for NewsArticle {
    fn summarize(&self) -> String {
        format!("{}, by {} ({})", self.headline, self.author, self.location)
    }
    // We skip summarize_author(), so NewsArticle uses the default one.
}

impl Summary for Tweet {
    fn summarize(&self) -> String {
        format!("{}: {}", self.username, self.content)
    }

    // EXPLAIN: We are overriding the default implementation here.
    fn summarize_author(&self) -> String {
        format!("@{}", self.username)
    }
}

// ==========================================
// 4. TRAITS AS PARAMETERS (The Real Power)
// ==========================================

// EXPLAIN: Instead of requiring a specific struct, we accept ANY struct
// that has signed the `Summary` contract.
pub fn notify(item: &impl Summary) {
    println!("Breaking news! {}", item.summarize());
}

// EXPLAIN: The above is actually "syntax sugar" for a Trait Bound.
// This is the "real" way Rust writes it behind the scenes:
pub fn notify_bound<T: Summary>(item: &T) {
    println!("Breaking news! {}", item.summarize());
}

// EXPLAIN: Trait Bounds let us enforce MULTIPLE contracts.
// Here, T must implement BOTH Summary AND the standard library's Display trait.
// pub fn notify_multiple<T: Summary + std::fmt::Display>(item: &T) {}

fn main() {
    let tweet = Tweet {
        username: String::from("horse_ebooks"),
        content: String::from("of course, as you probably already know, people"),
        reply: false,
        retweet: false,
    };

    let article = NewsArticle {
        headline: String::from("Penguins win the Stanley Cup Championship!"),
        location: String::from("Pittsburgh, PA, USA"),
        author: String::from("Iceburgh"),
        content: String::from(
            "The Pittsburgh Penguins once again are the best \
             hockey team in the NHL.",
        ),
    };

    // ---------------------------------------------------------
    // TESTS
    // ---------------------------------------------------------

    // ANCHOR: [TRT-01]
    println!("1 New Tweet: {}", tweet.summarize());
    println!("Article Summary: {}", article.summarize());

    // Testing the default implementation vs overridden implementation
    println!("Tweet Author: {}", tweet.summarize_author());
    println!("Article Author: {}", article.summarize_author());

    // Using the function that accepts ANY type with the Summary trait
    notify(&tweet);
    notify(&article);
}
