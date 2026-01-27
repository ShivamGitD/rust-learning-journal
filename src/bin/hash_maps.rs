//! The type HashMap<K, V> stores a mapping of keys of type K to values of type V using a hashing function,
//! which determines how it places these keys and values into memory.
//!
//! Hash maps are useful when you want to look up data not by using an index,
//! as you can with vectors, but by using a key that can be of any type.
//!
//! For example, in a game, you could keep track of each team’s score in a hash map
//! in which each key is a team’s name and the values are each team’s score.
//! Given a team name, you can retrieve its score.

use std::collections::HashMap;

fn main() {
    // Creating a new Hash Map
    let mut scores = HashMap::new();

    scores.insert(String::from("Blue"), 10);
    scores.insert(String::from("Yellow"), 50);

    // hash map are homogeneous: All of the keys must have the same type,
    // and all of the values must have the same type.

    // Managing Ownership in Hash Maps
    let field_name = String::from("Favorite color");
    let field_value = String::from("Blue");
    //
    let mut map = HashMap::new();
    map.insert(field_name, field_value);
    // field_name and field_value are invalid at this point, try using them and
    // see what compiler error you get!

    // Accessing Values in a Hash Map
    let team_name = String::from("Blue");
    let score = scores.get(&team_name).copied().unwrap_or(0);
    // Here, score will have the value that’s associated with the Blue team,
    // and the result will be 10. The get method returns an Option<&V>; if there’s no value for that key in the hash map, get will return None.
    // This program handles the Option by calling copied to get an Option<i32> rather than an Option<&i32>,
    // then unwrap_or to set score to zero if scores doesn’t have an entry for the key.
    println!("score of blue is :{score}");

    // Updating a Hash_Map
    //
    // Overwriting a value (means key and value already exists)
    scores.insert(String::from("Blue"), 15);
    scores.insert(String::from("Yellow"), 25);
    //
    // Adding a Key and Value Only If a Key Isn’t Present
    scores.entry(String::from("Green")).or_insert(50);
    scores.entry(String::from("Blue")).or_insert(50);
    // This will not change the value of "Blue" because it already exists and have value of 10.
    println!("{scores:?}");
    // Iterating over each key-value pair
    for (key, value) in &scores {
        println!("{key}: {value}");
    }

    // Updating value Based on the Old values
    let text = "hello world wonderful world";
    let mut map = HashMap::new();
    for word in text.split_whitespace() {
        let count = map.entry(word).or_insert(0);
        *count += 1;
    }
    println!("{map:?}");
    // output - {"world": 2, "hello": 1, "wonderful": 1}
    // Iterating over a hash map is an arbitrary order.
    // The split_whitespace method returns an iterator over subslices, separated by whitespace, of the value in text.
    // The or_insert method returns a mutable reference (&mut V) to the value for the specified key.
    // Here, we store that mutable reference in the count variable, so in order to assign to that value,
    // we must first dereference count using the asterisk (*). The mutable reference goes out of scope at the end of the for loop,
    // so all of these changes are safe and allowed by the borrowing rules.
}
