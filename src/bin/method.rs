//! Methods are similar to functions.
//! Unlike functions, methods are defined within the context of a struct (or an enum or a trait
//! object)
//! Their first parameter is always `self`, which represents the instance of the struct the method
//! is being called on.
//! In this we'll use `impl` keyword(short for implementation) is used to define functions and
//! methods that belong to a specific struct, enum, or trait.
//! The `impl` block define the Behavior (the "how")

#[derive(Debug)]
struct Rectangle {
    width: u32,
    height: u32,
}

impl Rectangle {
    // This function is accessible to all object of Rectangle
    // We chose `&self` for the same reason as we used `&Rectangle` in function versoin.
    // Here the `&self` is actually short for `self: &Self`.
    fn area(&self) -> u32 {
        self.width * self.height
    }
    // Methods can take ownership of self, borrow self immutably, as we've done here,
    // or borrow self mutably, just as they can any other parameter.

    // we can choose to give a method the same name as one of struct's fields(like Rectangle).
    fn width(&self) -> bool {
        self.width > 0
    }

    // Methods with more parameters
    fn can_hold(&self, other: &Rectangle) -> bool {
        self.width > other.width && self.height > other.height
    }

    // Associated functions
    // These aren't the methods are often used for constructors that will return a new instance of
    // the struct.
    // These are often called `new`, but new isn't special name.
    // In below Example, we used an associated fucntion square that would have one dimension
    // parameter and use that as both height and width which makes easier to create a square
    // Rectangle rather than having the same value twice.
    fn square(size: u32) -> Self {
        Self {
            width: size,
            height: size,
        }
    }
}

// Mutliple impl blocks
// impl Rectangle {
//     fn can_hold(&self, other: &Rectangle) -> bool {
//         self.width > other.width && self.height > other.height
//     }
// }
// There is not reason to seperate these methods into multiple impl blocks here,
// but this is valid syntax. We'll see a case in which multiple impl blocks useful in traits topic.

fn main() {
    let rect1 = Rectangle {
        width: 30,
        height: 50,
    };
    let rect2 = Rectangle {
        width: 10,
        height: 40,
    };
    let rect3 = Rectangle {
        width: 60,
        height: 45,
    };
    // To call associated function(square) we use `::` with struct name(Rectangle).
    let sq = Rectangle::square(3);

    println!(
        "The area of the rectangle is {} square pixels where it's width {}ly exist.",
        rect1.area(),
        rect1.width(),
    );

    println!("Can rect1 hold rect2? {}", rect1.can_hold(&rect2));
    println!("Can rect1 hold rect3? {}", rect1.can_hold(&rect3));
    println!("The square is {}", sq.area());
}

// In Rust, when you call a method with object.something(), Rust automatically add &, &mut, * so
// that object matches the signature of the method.For example:
// p1.distance(p2)
// (&p1).distance(&p2)
// both are same in Rust.
