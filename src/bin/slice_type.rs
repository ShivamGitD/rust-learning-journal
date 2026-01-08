//! Slices let you reference a contiguous sequence of elements in a collecion.
//! A slice is a kind of reference, so it doesn't have ownership.

// fn main() {
//     // here we need 'mut' keyword because we are going to use s.clear() which will give error
//     with first_word
//     let mut s = String::from("hello world");
//
//     let word_length = first_word_without_string_slice(&s); // word_length will get the value of s
//
//     let first_word = first_word_with_string_slice(&s); // immutable borrow occurs
//
//     // String Slices (for reference image look at ../../assets/String_Slices.jpg )
//     // let len = s.len();
//     // let hello = &s[0..5];
//     // let world = &s[6..11];
//     //
//     // for specific slicing
//     // let slice = &s[3..len];
//     // let slice = &s[3..];
//     //
//     // for entire slicing
//     // let slice = &s[0..len];
//     // let slice = &s[..];
//
//     s.clear(); // this will empties the string, making it equal to ""
//
//     println!("The first word is: {word_length}"); // this will show the length
//
//     // this will give error since we emptied the string with s.clear() (immutable borrow use
//     here)
//     println!("The first word is: {first_word}");
//
//     // Note: Rust disallows the mutable reference in clear() and immutable reference in
//     first_word from existing at the same time, and compilation fails.
//
//     // now word has value 5 but s is not useful since it is emptied
// }
//
// fn first_word_without_string_slice(s: &String) -> usize {
//     let bytes = s.as_bytes(); // as_bytes() will convert string into array
//
//     for (i, &item) in bytes.iter().enumerate() {
//         if item == b' ' {
//             // on finding space we return the position
//             return i;
//         }
//     }
//
//     s.len() // if no space found the length of string is returned
// }

fn main() {
    let my_string = String::from("hello world");

    // `first_word` works on slices, whether partial or whole.
    let word = first_word_with_string_slice(&my_string[0..6]);
    println!("The word is: {word}");

    let word = first_word_with_string_slice(&my_string[..]);
    println!("The word is: {word}");

    // `first_word` also works on references of `String`s, which are equivalent to whole slices of
    // `String`s.
    let word = first_word_with_string_slice(&my_string);
    println!("The word is: {word}");
    let my_string_literal = "hello world";
    println!("The word is: {word}");

    // `first_word` works on slices of string literals, whether partial or whole.
    let word = first_word_with_string_slice(&my_string_literal[0..6]);
    println!("The word is: {word}");
    // let word = first_word_with_string_slice(&my_string_literal[..]);

    // Because string literals *are* string slices already,
    // this works too, without the slice syntax!
    let word = first_word_with_string_slice(my_string_literal);

    println!("The word is: {word}");

    // Array Slices
    let a = [1, 2, 3, 4, 5];

    let slice = &a[1..3];
    assert_eq!(slice, &[2, 3]);
}

// first_word function with using slices, here &str can accept String, slice and string literals
fn first_word_with_string_slice(s: &str) -> &str {
    let bytes = s.as_bytes(); // as_bytes() will convert string into array

    for (i, &item) in bytes.iter().enumerate() {
        if item == b' ' {
            // now we return first_word
            return &s[0..i];
        }
    }

    // &s[..] is needed for &String parameter but here parameter is &str, So we simply use s
    s // if no space found string is returned
}
