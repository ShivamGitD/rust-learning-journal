//! unlike rust enums give you a way of saying a value is one of a possible set of values.
//! For example,

//! enum IpAddrKind {
//!     V4,
//!     V6,
//! }

//! At this moment we don't have a way to store actual IP address data; we only know what kind it
//! is. This problem can be tackled with structs as following:
//! struct IpAddr {
//!     kind: IpAddrKind,// enum field that we defined early
//!     address: String,
//! }

//! Representing without using struct we can do following
//! enum IpAddr {
//!     V4(String),
//!     V6(String),
//! }

// changing types of enum
// #[derive(Debug)]
// enum IpAddr {
//     V4(u8, u8, u8, u8),
//     V6(String),
// }

// wide variety of types embedded in this one
// enum Message {
//     Quit,
//     Move { x: i32, y: i32 }, // has name fields like struct
//     Write(String),
//     ChangeColor(i32, i32, i32),
// }

// Defining same as in struct
// struct QuitMessage; // unit struct
// struct MoveMessage {
//  x: i32,
//  y: i32,
// };
// struct WriteMessage(String); // tuple struct
// struct ChangeColorMessage(i32, i32, i32) // tuple struct

// We are also able to define methods on enums,
// impl Message {
//     fn call(&self) {
//         println!("Your message is {:?}", self);
//     }
// }

fn main() {
    println!(
        "This program contains enum and there are some warnings about use of variable and other things which led remaining code to be commented."
    );
    println!(
        "This happened because now we don't know how to extract values from enum which we'll understand from match_control_flow.rs file"
    );
    // Below are two instances of each of the two variants of IpAddrKind
    // let four: IpAddrKind = IpAddrKind::V4;
    // let six: IpAddrKind = IpAddrKind::V6;

    // let home: IpAddr = IpAddr {
    //     kind: IpAddrKind::V4,
    //     address: String::from("127.0.0.1"),
    // };

    // let loopback: IpAddr = IpAddr {
    //     kind: IpAddrKind::V6,
    //     address: String::from("::1"),
    // };

    // without using struct
    // let home: IpAddr = IpAddr::V4(String::from("127.0.0.1"));

    // let home: IpAddr = IpAddr::V4(128, 0, 0, 1);
    // println!("you home address is {:?}", home);
    //
    // let loopback = IpAddr::V6(String::from("::1"));
    // println!("Your loopback address i {:?}", loopback);

    // let msg: Message = Message::Write(String::from("Hello"));
    // m.call();
}

// for instance, define a function that takes any IpAddrKind:
// fn route(ip_kind: IpAddrKind) -> {}
//
// we can call this function with either variant:
// route(IpAddrKind::V4);
// route(IpAddrKind::V6);
