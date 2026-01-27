//!Rust’s standard library includes a number of very useful data structures called collections.

//! A `vector` allows you to store a variable number of values next to each other.

//! A `string` is a collection of characters.
//! We’ve mentioned the String type previously, but in this program, we’ll talk about it in depth.

//! A hash map allows you to associate a value with a specific key.
//! It’s a particular implementation of the more general data structure called a map.

fn main() {
    // Vector - Vec<T>
    // creating a vector
    // let v: Vec<i32> = Vec::new(); // here v will hold the elements of i32 type
    // Vectors are implemented using generics.
    // Rust conveniently provides the vec! macro,
    // which will create a new vector that holds the values you give it.
    // let v = vec![1, 2, 3];

    // Updating a Vector
    // Old way -
    // Vec::new() + push: When you call Vec::new(), Rust allocates 0 bytes.
    // The 1st push forces it to find memory on the heap.
    // As you push more items, the Vector fills up. Once full,
    // it must allocate a larger chunk of memory, copy all existing items to the new spot,
    // and free the old memory. This is expensive.
    // let mut v = Vec::new();
    // v.push(1);
    // v.push(2);
    // v.push(3);
    // v.push(4);
    //
    // The vec! way (Clean);
    // let v = vec![1, 2, 3, 4];
    // Below creates a vector of 50 integers, all set to 0
    // let v = vec![0; 50];

    // NOTE-
    // You should use Vec::new() (or better yet,
    // Vec::with_capacity()) when you don't know the values yet.
    // For example, if you are reading user input in a loop or processing a file line-by-line,
    // you cannot use the vec![] macro because the data doesn't exist at the start of the block.

    // Vec::with_capacity() -
    // When you use Vec::new(), the vector starts with capacity 0.
    // As you push elements, it fills up. When it runs out of space,
    // Rust performs a generic "growth" procedure (usually doubling the size):
    // 1. It asks the OS for a new, larger chunk of memory.
    // 2. It copies all existing items from the old chunk to the new one.
    // 3. It frees the old chunk.
    // If you have a loop running 1,000,000 times,
    // this "allocate-copy-free" dance happens multiple times, wasting CPU cycles.
    let mut v = Vec::with_capacity(10);
    for i in 0..20 {
        v.push(i);
    }
    // Here on 11th element it doubles the size,
    // Which means in with_capacity when we initialize it with 10
    // It reserves 10 elements memory at starting and doubles it on 11th (which is 20).

    // Reading Elements of Vectors
    // There are two ways to reference a value stored in a vector:
    // via indexing or by using the get method.
    //
    // Via indexing
    let third: &i32 = &v[2];
    println!("The third element is {third}");
    //
    // Via get method;
    let third: Option<&i32> = v.get(2);
    match third {
        Some(third) => println!("The third element is {third}"),
        None => println!("There is no third element."),
    }

    // Note -
    // If we give reference of vector we can't update or modify it.

    // Iterating Over the Values in Vector
    for i in &v {
        print!("{i}, ");
    }
    println!("Vector ends");

    // We can also iterate over mutable references to each element in a mutable vector in order to make changes to all the elements.
    let mut v = vec![100, 32, 57];
    for i in &mut v {
        *i += 50;
    }
    println!("{}, {}, {}", &v[0], &v[1], &v[2]);
    // To change the value that the mutable reference refers to,
    // we have to use the * dereference operator to get to the value in i before we can use the += operator.

    // Using Enum to store multiple types
    // Vectors can only store values that are of same type.
    // We can use enum like this to store multiple values of different types.
    enum SpreadsheetCell {
        Int(i32),
        Float(f64),
        Text(String),
    }
    let row = vec![
        SpreadsheetCell::Int(3),
        SpreadsheetCell::Text(String::from("blue")),
        SpreadsheetCell::Float(10.12),
    ];
    // This loop "reads" the fields, satisfying the compiler
    for cell in &row {
        match cell {
            SpreadsheetCell::Int(i) => println!("Found an integer: {}", i),
            SpreadsheetCell::Float(f) => println!("Found a float: {}", f),
            SpreadsheetCell::Text(s) => println!("Found text: {}", s),
        }
    }

    // Like any other struct, a vector is freed when it goes out of scope.

    // For more info check - https://doc.rust-lang.org/std/vec/struct.Vec.html
}
