//! The `String` type, which is provided by Rust's standard library rather than coded into core
//! language, is a growable, mutable, owned, UTF-8 encoded string type.
//! Strings are UTF-8 encoded, so we can inclued any properly encoded data in them.

fn main() {
    // Creation of Strings
    // let mut s = String::new(); This creates an empty string which can be modified later.
    let data = "initial contents";

    let s = data.to_string();
    println!("{s}");
    // The method also works on a literal directly
    let s = "initial contents".to_string();
    println!("{s}");

    // using String::from()
    let s = String::from("initial contents");
    println!("{s}");

    // Note-
    // String::from can only works only work on string literals,
    // to_string() can work on anything(&str, i32, bool)

    // String Updation
    let mut s = String::from("foo");
    s.push_str("bar"); // pust_str(&str) take string slice but not it's ownership
    let s1 = "foo"; // We can assign another string slice,
    s.push_str(s1); // Then pass that string slice to pust_str(&str)
    println!("{s}, {s1}"); // here s1 works since it's ownership is not given away

    // The push method takes a single character as a parameter and adds it to the String.
    // Below adds the letter l to a String using the push method.
    let mut s = String::from("lo");
    s.push('l');
    println!("{s}");

    // String Concatenation with `+` or `format!`

    let s1 = String::from("Hello ");
    let s2 = String::from("world!");
    let s3 = s1 + &s2; // Here s1 has been moved and can no longer be used
    // The + operator uses the add method, whose signature looks something like this:
    // fn add(self, s: &str) -> String {
    // That is why we used `&s2` instead of `s2`
    println!("{s3}");

    // Note-
    // the type of &s2 is &String, not &str, as specified in the second parameter to add.
    // It does compile because the compiler can coerce the &String argument into a &str.
    // When we call the add method, Rust uses a deref coercion, which here turns &s2 into &s2[..].

    let s1 = String::from("tic");
    let s2 = String::from("tac");
    let s3 = String::from("toe");

    let s = s1 + "-" + &s2 + "-" + &s3; // s would be "tic-tac-toe"
    // This one is difficult to see or read.
    println!("{s}");

    // Combining strings in more complicated ways, we can instead use the `format!` macro:
    let s1 = String::from("tic");
    let s2 = String::from("tac");
    let s3 = String::from("toe");

    let s = format!("{s1}-{s2}-{s3}");
    println!("{s}");
    // Works same but better readable

    // INDEXING into Strings
    // Rust doesn't support indexing in Strings
    // Reason-
    // Rust doesn’t allow us to index into a String to get a character is that indexing operations are expected to always take constant time (O(1)).
    // But it isn’t possible to guarantee that performance with a String,
    // because Rust would have to walk through the contents from the beginning to the index to determine how many valid characters there were.

    // String Slicing
    let hello = "Здравствуйте";
    let s = &hello[0..4]; // This will contain first 4 bytes of the string, which is "3д",
    // The point is, It does not work like array or vector it takes byte space.
    // let s = &hello[0..1] // This code fails because each character is of 2 bytes and range only
    // wants 1 byte.
    // Be cautious while specifying range for slicing.
    println!("{s}");

    // Iterating Over Strings
    for c in "Зд".chars() {
        println!("{c}");
    }
    // Output -
    // 3
    // д

    // bytes method returns each raw bytes
    for b in "Зд".bytes() {
        println!("{b}");
    }
    // Output -
    // 208
    // 151
    // 208
    // 180
}
