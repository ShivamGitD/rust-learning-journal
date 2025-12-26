//! In this condition and looping is described

//main function
fn main() {
    // Condition ->

    let number = 3;

    // the condition must be bool type otherwise error will be shown
    // on if number {} error will be generated
    if number > 5 {
        println!("condition was true");
    } else {
        println!("condition was false");
    }

    let number = 6;

    if number % 3 == 0 {
        println!("number is divisible by 3.");
    } else if number % 2 == 0 {
        println!("number is divisible by 2.");
    } else {
        println!("number is self divisible.");
    }

    let condition = true;
    let number = if condition { 5 } else { 6 }; // type of each arm must be same

    println!("The value of number is: {number}");

    // Loops ->

    // loop {
    //     println!("again!");
    // }
    // the above won't stop printing "again!"
    // ctrl-c needed to stop it

    // Retruning values from Loops
    // just add value you want to return after `break` expression you use to stop the loop
    let mut counter = 0;
    let result = loop {
        counter += 1;

        // break only exits current loop while return exit the current function
        if counter == 10 {
            break counter * 2;
        }
    };
    println!("The result is: {result}");

    // Disambiguating with loop labels
    let mut count = 0;
    // for loop labeling use 'loop_lable_name : loop {...}
    'counting_up: loop {
        println!("count = {count}");
        let mut remaining = 10;

        loop {
            println!("remaining = {remaining}");
            if remaining == 9 {
                break; // this will only exit inner loop
            }
            if count == 2 {
                break 'counting_up; // this will exit outer since the label is specified
            }
            remaining -= 1;
        }

        count += 1;
    }
    println!("End count = {count}");

    // while loop
    let mut number = 3;
    while number != 0 {
        println!("{number}");
        number -= 1;
    }

    // looping through collection

    let a = [10, 20, 30, 40, 50];
    let mut index = 0;

    // using while loop
    while index < 5 {
        println!("The value is: {}", a[index]);
        index += 1;
    }

    // using for loop
    for element in a {
        println!("The value is: {element}");
    }

    // countdown using for loop with Range and rev
    for number in (1..4).rev() {
        println!("{number}!");
    }
}
