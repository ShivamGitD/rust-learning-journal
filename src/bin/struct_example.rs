//! This program tells us that when we might want to use structs.

// Program That calculates area
// fn main() {
//     let width1 = 30;
//     let height1 = 50;
//
//     println!(
//         "The area of the rectangle is {} square pixels",
//         area(width1, height1)
//     );
// }
// fn area(width: u32, height: u32) -> u32 {
//     width * height
// }
// the above program is not much readable because area function is supposed to calculate
// the area of one rectangle but the function has two parameters in which it is not clear
// whether they are related to each other

// To make the code more readable lets use Tuple type
// fn main() {
//     let rect1 = (30, 50);
//     println!(
//         "The area of the rectangle is {} square pixels.",
//         area(rect1)
//     );
// }
// fn area(dimensions: (u32, u32)) -> u32 {
//     dimensions.0 * dimensions.1
// }
// In the above program we don't know which one is height and which one is width
// If we need to draw an actual rectangle on screen this could be a hassle

// Refactoring with Structs
#[derive(Debug)] // This is used for implementing `Rectangle`
struct Rectangle {
    width: u32,
    height: u32,
}

fn main() {
    let rect1 = Rectangle {
        width: 30,
        height: 50,
    };
    println!(
        "The area of the rectangle is {} square pixels.",
        area(&rect1) // here we pass rect1 as reference since we can't give away ownership
    );

    println!("rect1 is {rect1:#?}"); // {:?} -> Debug on same line, {:#?} -> Debug on multiline
    // another way to print out a value using Debug format to use `dbg!` macro, which takes
    // ownership of an expression but it can also give error which we will discuss in Redirecting
    // errors.
    dbg!(&rect1);
}

// here we only borrow struct instead of taking it's ownership
fn area(rectangle: &Rectangle) -> u32 {
    rectangle.width * rectangle.height
}
