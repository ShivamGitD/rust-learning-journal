//! Data Types

//! adding type annotation (like : u32) during parsing or changing the value type
//! Ex-> let guess: u32 = "42".parse().expect("Not a number");

//! Scalar Types

//! It represents a single value.
//! Rust has four primary scalar types: integers, floating-point numbers, Booleans and characters.

//! 1. Integer Types
//!
//! signed integer types start with i and usigned integer types start with u).
//! signed integers -> i8, i16, i32, 164, i128 and isize(Architecture-dependent)
//! unsigned integers -> u8, u16, u32, u64, u128 and usize(Architecture-dependent)
//! where last number shows space taken in bits by that integer.
//! signed variants can store -(2ⁿ⁻¹) to 2ⁿ⁻¹-1 inclusive
//! usigned variants can store 0 to 2ⁿ⁻¹

//! Integer Literals ->
//! Decimal - 98_222, Hex - 0xff, Octal - 0o77, Binary - 0b1111_0000, Byte(u8 only) - b'A'

//! Integer Overflow ->
//! In sort, if value of any variable crosses the annotated type limit, cause integer overflow

//! To handle overflow, following families of methods provided by the standard library for
//! primitive numeric types -
//!
//! * Wrap in all modes with the `wrapping_*` methods, such as `wrapping_add`.
//! * Return the None value if there is overflow with the `checked_*` methods.
//! * Return the value and a Boolean indicating whether there was overflow with the`overflowing_*`.
//! * Saturate at the value's minimum or maximum values with the `saturating_*` methods.
//!

//! 2. Floating-point Types- f32 and f64(comes with more precision as compare to f32)
//!

/// main function
fn main() {
    // addition +, subraction -, divison /, multiplication *, remainder %
    let truncated = -5 / 3; // -1.666 -> takes closest value to zero -> -1.666
    // in python -1.666 -> 2 because it takes lower value
    // for same result as python -> let resutl = (-5_i32).div_euclid(3);
    println!("answer of -5 / 3 is: {truncated}"); // output = -1

    // Boolean values -> true, false
    // let t = true;
    // let f: bool = false; // with explicit type annotation

    // character type take char values
    // let c = 'z';
    // let z: char = 'Z'; explicit type annotation
    // let heart_eyed_cat = '😻';

    // Compound Types - tuples and arrays

    // Tuple -
    let tup: (i32, f64, u8) = (500, 6.4, 1);
    let (x, y, z) = tup; // distructuring from tuple to get values individually
    let decimal_value = tup.1; // use `.` followed by index number of tuple,here 6.4 assigned.
    // blank or empty tuple is called `unit`, its value and type both written ()
    // and represent an empty value or empty return type.
    println!("x: {x}, y: {y}, z: {z}, decimal_value: {decimal_value}");

    // Array -
    let a = [1, 2, 3, 4, 5];
    // array is useful when its size doesn't need to change
    println!("{:?}", a);
    let months = [
        "January",
        "February",
        "March",
        "April",
        "May",
        "June",
        "July",
        "August",
        "September",
        "October",
        "November",
        "December",
    ];
    let a: [i32; 5] = [1, 2, 3, 4, 5]; // array type annotation [type; number of elements]
    println!("{:?}", a);
    let a = [3; 5]; // will become let a = [3, 3, 3, 3, 3]
    let first = a[0]; // accessing elements from array by using index which starts from 0
    // We can't access array element over the array last index
    println!("{:?}", a);
    println!("{:?}", months);
    println!("first element of a: {first}");
}
