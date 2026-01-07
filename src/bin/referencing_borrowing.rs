//! A reference is like a pointer in that it's an address we can follow
//! to access the data stored at that address;
//! look at following for better understanding ../../assets/references_Borrowing.jpg

fn main() {
    let mut s1 = String::from("Hello");

    let len = calculate_length(&s1);

    change(&mut s1); // if we don't use mut we can't change it even after referencing

    println!("The length of '{s1}' is {len}.");

    // dangling reference calling
    let reference_to_nothing = dangle();
    println!("{reference_to_nothing}");

    /*
     * If you have mutable reference to a value, you can have no other references to that value.
     * let mut s = String::from("Hello");
     * let r1 = &mut s;// first and only reference
     * let r2 = &mut s;// Now it will show error
     * To make it work use curly braces
     * {
     * let r1 = &mut s;
     * }
     * let r2 = &mut s;
     *
     * We also cannot have a mutable reference while we have an immutable one to the same value.
     * let r1 = &s; // immutable borrow
     * let r2 = &s; // another immutable borrow
     * let r3 = &mut s; // now we have problem because we didn't use r1 and r2
     *
     * let mut s = String::from("hello");
     * let r1 = &s; // no problem
     * let r2 = &s; // no problem
     * println!("{r1} and {r2}");
    // Variables r1 and r2 will not be used after this point.
     * let r3 = &mut s; // no problem
     * println!("{r3}");
     */
}

// here we'll use $str instead of &String because it can read (&text) and ("hello") both from
// function while &String can only reference (&text) which is Deref Coercion
fn calculate_length(s: &str) -> usize {
    // s is reference to a string
    s.len()
} // Here, s goes out of scope but it doesn't have ownership of s1, so s1 isn't dropped

// NOTE -> The opposite of referencing by using & is derefrencing, which is accomplished with the
// dereference operator, *.

// here we used &String because we want changes in it
fn change(some_string: &mut String) {
    some_string.push_str(", world");
}

// Dangling References Handling
fn dangle() -> String {
    String::from("Hello") // here we can't return & because this string will be dropped at the end of function
}
