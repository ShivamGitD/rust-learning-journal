//! Rust has a number of features that allow you to manage your code's organization.
//! These features, sometimes collectively referred to as the module system,include:
//!
//! Packages - A Cargo feature that lets you build, test, and share crates.
//! Crates - A tree of modules that produces a library or executables.
//! Modules and use - Let you control the organization, scope, and privacy of paths.
//! Paths - A way of naming an item, such as struct, function, or module.

//!//!Let’s walk through what happens when we create a package. First, we enter the command cargo new my-project:
//!
//!$ cargo new my-project
//!     Created binary (application) `my-project` package
//!$ ls my-project
//!Cargo.toml
//!src
//!$ ls my-project/src
//!main.rs

//! Working of modules:
//! 1. Start from the crate root: When compiling a crate, the compiler first looks in the crate root file for code to compile.
//! 2. Declaring modules: In the crate root file, you can declare new modules;
//!    say you declare a “garden” module with mod garden;. The compiler will look for the module’s code in these places:
//!    Inline, within curly brackets that replace the semicolon following mod garden
//!    In the file src/garden.rs
//!    In the file src/garden/mod.rs
//! 3. Declaring submodules: In any file other than the crate root, you can declare submodules. For example,
//!    you might declare mod vegetables; in src/garden.rs. The compiler will look for the submodule’s code within the directory named for the parent module in these places:
//!    Inline, directly following mod vegetables, within curly brackets instead of the semicolon
//!    In the file src/garden/vegetables.rs
//!    In the file src/garden/vegetables/mod.rs
//! 4. Paths to code in modules: Once a module is part of your crate,
//!    you can refer to code in that module from anywhere else in that same crate,
//!    as long as the privacy rules allow, using the path to the code.
//!    For example, an Asparagus type in the garden vegetables module would be found at crate::garden::vegetables::Asparagus.
//! 5. Private vs. public: Code within a module is private from its parent modules by default.
//!    To make a module public, declare it with pub mod instead of mod.
//!    To make items within a public module public as well, use pub before their declarations.
//! 6. The `use` keyword: Within a scope, the use keyword creates shortcuts to items to reduce repetition of long paths.
//!    In any scope that can refer to crate::garden::vegetables::Asparagus, you can create a shortcut with use crate::garden::vegetables::Asparagus;,
//!    and from then on you only need to write Asparagus to make use of that type in the scope.
//!
//! Here, we create a binary crate named backyard that illustrates these rules.
//! he crate’s directory, also named backyard, contains these files and directories:
//! For more info look at ../../assets/packages_crates_modules1.jpg

//! The crate root file in this case is src/main.rs, and it contains:
//! Filename: src/main.rs
//!
//! use crate::garden::vegetables::Asparagus;
//!
//! pub mod garden;
//!
//! fn main() {
//!     let plant = Asparagus {};
//!     println!("I'm growing {plant:?}!");
//! }
//!
//!The pub mod garden; line tells the compiler to include the code it finds in src/garden.rs, which is:
//! Filename: src/garden.rs
//!
//! pub mod vegetables;
//!
//! Here, pub mod vegetables; means the code in src/garden/vegetables.rs is included too. That code is:
//!
//! #[derive(Debug)]
//! pub struct Asparagus {}

//! Modules let us organize code within a crate for readability and easy reuse.
//! Modules also allow us to control the privacy of items because code within a module is private by default.
//! Private items are internal implementation details not available for outside use.
//! We can choose to make modules and the items within them public, which exposes them to allow external code to use and depend on them.

//! As an example, let’s write a library crate that provides the functionality of a restaurant.
//! We’ll define the signatures of functions but leave their bodies empty to concentrate on the organization of the code rather than the implementation of a restaurant.
//!
//! mod front_of_house {
//!     mod hosting {
//!         fn add_to_waitlist() {}
//!
//!         fn seat_at_table() {}
//!     }
//!
//!     mod serving {
//!         fn take_order() {}
//!
//!         fn serve_order() {}
//!
//!         fn take_payment() {}
//!     }
//! }
//!
//! This tree shows how some of the modules nest inside other modules (../../assets/packages_crates_modules2.jpg);

//! Paths & Module Navigation

//! Just like a filesystem, Rust uses Paths to locate items (functions, structs, etc.) in the module tree.
//!
//! The Separator: ::
//! 1. Two Types of Paths
//!
//!     Absolute Path: Starts from the root.
//!
//!         Keyword: crate (think of this as / in a shell).
//!
//!         Usage: Best when code likely won't move relative to the root.
//!
//!         Example: crate::front_of_house::hosting::add_to_waitlist
//!
//!     Relative Path: Starts from the current location.
//!
//!         Keywords: self (current module), super (parent module), or just the module name.
//!
//!         Usage: Best when code moves together within a module.
//!
//!         Example: front_of_house::hosting::add_to_waitlist
//!
//! 2. The super Keyword
//!
//!     Function: targets the parent module.
//!
//!     Analogy: Equivalent to .. in a filesystem.
//!
//!     Why use it? If you rearrange the module tree, children and parents usually stay related. Using super means you don't have to rewrite the path if the parent moves.
//!
//! 3. Privacy Rules (The pub Keyword)
//!
//! By default, everything in Rust is private.
//!
//!     Child modules can see everything in their Parent.
//!
//!     Parent modules cannot see inside Children unless explicit permission is given.
//!
//! To make an item accessible:
//!
//!     Add pub to the Module (unlocks the door).
//!
//!     Add pub to the Item inside (functions, structs, etc.).
//!
//!        Note: pub mod alone is not enough; it only allows ancestors to refer to the module, not access its inner code.
//!
//! 4. Privacy in Data Types
//!
//! There is a critical difference in how pub affects complex data types:
//! Type-> Effect of pub
//! Structs->Granular. Making a struct pub keeps its fields private. You must manually make each specific field pub. If any field is private, you need a public constructor function.
//! Enums->Global. Making an enum pub automatically makes all its variants public.

//! How to Define Modules (3 Ways)
//!
//! This is the part that confuses people. You can define modules in three different ways depending on how big they are.
//! Method A: The "Inline" Module (Small)
//!
//! You define the module right inside the current file using curly braces {}. This is good for small units, like tests.
//!
//!     Syntax: mod name { ... }
//!
//! Rust
//!
//!  inside src/lib.rs
//!
//! mod front_of_house {
//!     // We are defining the module content right here
//!     fn taking_orders() {}
//! }
//!
//! Method B: The "File System" Module (Medium)
//!
//! When a module gets too big, you move it to its own file.
//!
//! Step 1: The Declaration (The Map) You must tell Rust that this file exists. You do this in the parent file (usually src/lib.rs or src/main.rs) using a semicolon ; instead of braces.
//!
//!     Syntax: mod name; (Note the semicolon!)
//!
//! Rust
//!
//! inside src/lib.rs
//! mod front_of_house; // Rust looks for src/front_of_house.rs
//!
//! Step 2: The Definition (The Content) You create a file named exactly the same as the module.
//! Rust
//!
//! inside src/front_of_house.rs
//! pub fn hosting() {
//!     println!("Hosting guests");
//! }
//!
//! Method C: The "Directory" Module (Large)
//!
//! If a module has its own sub-modules, you make it a folder.
//!
//! Structure:
//! Plaintext
//!
//! src/
//!  ├── lib.rs              (Contains: mod front_of_house;)
//!  └── front_of_house/     (Folder matches module name)
//!      ├── mod.rs          (The entry point for this folder)
//!      └── hosting.rs      (A submodule)
//!
//! (Note: In modern Rust, you can also use src/front_of_house.rs alongside a folder named src/front_of_house/ instead of using mod.rs).
//! Summary Table: How to tell Rust where to look
//! You write this code...->Rust looks for this file...
//! mod garden { ... }->It looks inside the curly braces (Inline).
//! mod garden;->It looks for src/garden.rs.
//! mod garden;->It also looks for src/garden/mod.rs (Legacy style).
//! ⚠️ The #1 Rookie Mistake
//!
//! Creating a file named utils.rs is not enough.
//! If you create src/utils.rs but do not write mod utils;
//! inside src/main.rs or src/lib.rs, Rust will completely ignore that file.
//! It won't compile it, and you can't use it.

//! Bringing Paths into Scope with the use Keyword
//!
//! The Core Concept: Creating Shortcuts
//!
//! The use keyword acts like a symbolic link or a shortcut.
//!
//! Imagine you have a file nested deep in folders: filesystem/users/documents/work/project/report.txt. Instead of clicking through all those folders every time you want to open it, you create a Desktop Shortcut called report.txt.
//!
//! In Rust, use brings a path into your current scope so you don't have to type the long version every time.
//! 1. Basic Example
//!
//! Let's look at the "Restaurant" code again.
//!
//! Without use (The Long Way): You have to type the full path every single time you call the function.
//! Rust
//!
//! pub fn eat_at_restaurant() {
//!     // Very tedious to type repeatedly
//!     crate::front_of_house::hosting::add_to_waitlist();
//!     crate::front_of_house::hosting::add_to_waitlist();
//! }
//!
//! With use (The Shortcut): We create a shortcut to the hosting module.
//! Rust
//!
//! mod front_of_house {
//!     pub mod hosting {
//!         pub fn add_to_waitlist() {}
//!     }
//! }
//!
//! Create the shortcut here
//! use crate::front_of_house::hosting;
//!
//! pub fn eat_at_restaurant() {
//!     // Now we can just use the shorter name
//!     hosting::add_to_waitlist();
//!     hosting::add_to_waitlist();
//! }
//!
//! 2. The "Idiomatic" Style (Best Practices)
//!
//! Rust developers follow a specific style guide on what exactly to bring into scope.
//! Rule A: For Functions -> Bring the Parent Module
//!
//! When using functions, we usually bring the parent module into scope, not the function itself.
//!
//!     Good: use crate::front_of_house::hosting; then call hosting::add_to_waitlist();
//!
//!     Bad: use crate::front_of_house::hosting::add_to_waitlist; then call add_to_waitlist();
//!
//! Why? If you just see add_to_waitlist(), it looks like a function defined locally in the same file. By keeping the hosting:: prefix, it is obvious that this function comes from a different module.
//! Rule B: For Structs & Enums -> Bring the Item Itself
//!
//! When using data types, we usually bring the full item into scope.
//!
//!     Good: use std::collections::HashMap; then use HashMap::new();
//!
//!     Bad: use std::collections; then use collections::HashMap::new();
//!
//! 3. Handling Naming Conflicts (as)
//!
//! Sometimes you need two things with the same name. For example, Rust has a Result type for formatting and a Result type for I/O. You can't import both as just Result.
//!
//! Use as to rename one of them (create an alias).
//! Rust
//!
//! use std::fmt::Result;
//! use std::io::Result as IoResult; // Renaming it to avoid conflict
//!
//! fn function1() -> Result {
//!     // ...
//! }
//!
//! fn function2() -> IoResult<()> {
//!     // ...
//! }
//!
//! 4. Re-exporting (pub use)
//!
//! Normally, when you use use, the shortcut is private. It's just for you. If you use pub use, you are saying: "I am importing this, and I am also making it available for others to use from here."
//!
//! This is useful for reorganizing complex internal code into a clean public API.
//!
//! Scenario:
//!
//!     Reality: Your code is messy: crate::internal::deep::nested::engine::start()
//!
//!     Goal: You want users to just type: crate::start()
//!
//! Rust
//!
//! mod internal {
//!     pub mod deep {
//!         pub mod nested {
//!             pub mod engine {
//!                 pub fn start() {}
//!             }
//!         }
//!     }
//! }
//!
//!
//! We re-export it from the root
//! pub use crate::internal::deep::nested::engine::start;
//!
//! fn main() {
//!     // Now an external user can just call:
//!     start();
//! }
//!
//! Summary
//!
//!     use: Creates a local shortcut to a path.
//!
//!     Functions: Import the parent module (to keep context).
//!
//!     Structs: Import the struct itself.
//!
//!     as: Rename items if names clash.
//!
//!     pub use: Import it and share it with the world (Re-export).

//! When your code grows too big for one file (like src/lib.rs or src/main.rs), you can split it into multiple files. Crucially, the module tree remains the same; only the physical location of the code changes.
//! How to Extract Modules (Step-by-Step)
//! Step 1: Extracting a Top-Level Module
//!
//! We want to move the front_of_house module out of the root file (src/lib.rs).
//!
//!     In src/lib.rs (The Parent): Replace the code block { ... } with a semicolon ;. This tells Rust: "Go look for a file named front_of_house.rs to find the code for this module."
//!     Rust
//!
//!     // src/lib.rs
//!     mod front_of_house; // Declaration only
//!
//!     pub use crate::front_of_house::hosting;
//!
//!     pub fn eat_at_restaurant() {
//!         hosting::add_to_waitlist();
//!     }
//!
//!     Create src/front_of_house.rs (The Child): Paste the module's contents here.
//!
//!         Note: You do not write mod front_of_house { ... } inside this file. The file itself acts as the container.
//!     Rust
//!
//!     // src/front_of_house.rs
//!     pub mod hosting {
//!         pub fn add_to_waitlist() {}
//!     }
//!
//! Step 2: Extracting a Sub-Module
//!
//! Now, let's say hosting (which is inside front_of_house) is also getting too big. We want to move it to its own file.
//!
//! Since hosting is a child of front_of_house, we need a folder to organize it.
//!
//!     In src/front_of_house.rs (The Parent): Change the hosting module to a declaration.
//!     Rust
//!
//!     // src/front_of_house.rs
//!     pub mod hosting; // Tells Rust to look for src/front_of_house/hosting.rs
//!
//!     Create a Folder: Make a directory named src/front_of_house/.
//!
//!     Create src/front_of_house/hosting.rs (The Child): Place the function definition here.
//!     Rust
//!
//!     // src/front_of_house/hosting.rs
//!     pub fn add_to_waitlist() {}
//!
//! Important Rules
//!
//!     The "One Declaration" Rule: You only use mod name; once in the module tree (in the parent file). You do not "include" files in every place you use them like in C++ or Python.
//!
//!     The Path Rule: Rust uses the file system hierarchy to match the module hierarchy.
//!
//!         If hosting is a child of front_of_house, the file hosting.rs must be inside a folder named front_of_house. You cannot just put hosting.rs in the src root.
//!
//! Alternate (Older) File Paths
//!
//! Rust supports an older style of naming files, which you might see in legacy code.
//! Modern Style (Preferred)->Older Style (Supported)
//! src/front_of_house.rs->src/front_of_house/mod.rs
//! src/front_of_house/hosting.rs->src/front_of_house/hosting/mod.rs
//
//     Why the change? The older style resulted in many files named mod.rs, which made it confusing to have multiple tabs open in an editor (e.g., "mod.rs", "mod.rs", "mod.rs").
//
// Summary
//
//     mod name;: Means "I declare a module here, but the code is in a file named name.rs".
//
//     Submodules: If a module has children in separate files, create a folder with the module's name.
//
//     use keyword: Has no effect on compiling files; it only creates shortcuts for names. mod is what actually loads the file.

fn main() {
    println!("This program only contains notes.");
}
