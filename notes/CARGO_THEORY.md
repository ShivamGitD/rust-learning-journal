# Cargo Theory

## What is cargo?
**Cargo** is Rust's build system and package manager. It handles following tasks-  
1. Building your *code*
2. Downloading libraries your code depends on
3. Building those libraries

To check Cargo version write the following command in the terminal-  
*$ cargo --version*  
the above command will tell you whether the cargo is installed or not.

> [!NOTE]
> Cargo helps us to add more dependencies for larger project.

## Project creation using *cargo*

*$cargo new hello_cargo*  
This command creates a new directory and project called hello_cargo.

*$cd hello_cargo*  
Now hello_cargo looks like as below-  
* hello_cargo
    1. .git
    1. .gitignore
    1. Cargo.toml
    1. src
        1. main.rs

On running **$cargo new** git files won't be generated and you can override this by **$cargo new --vcs=git**

In Cargo.toml,
```toml
[package]
name = "hello_cargo"
version = "0.1.0"
edition = "2024"

[dependencies]
``` 

###  What is toml?
- **TOML** *(Tom's Obvious, Minimal Language)* is Cargo's configuration format.
- ####  [package]  
  It is a section heading that indicates that the following statements are configuring a package.
- ####  [dependencies]  
  It is start of a section to list project's dependencies. In Rust, packages of code are referred to as **crates**.

### src/main.rs
```rust
fn main() {
  println("Hello,world!");
}
```
- Cargo has generated a "Hello, world!" program.

- Cargo expects source files in *src* directory. The top-level directory is just for README files, license information, configuration files, and anything else not related to code.

- Cargo helps to organize projects.

> [!NOTE]
> **$cargo init** command will create Cargo.toml file automatically in current directory.

## Building and Running Cargo Project

### **$cargo build**
  This command creates an executable file in target/debug/hello_cargo which can be run with following-  
  **$./target/debug/hello_cargo**

### **$cargo run**
 A This command compile the code and then run the resultant executable all in one command.  
  It didn't rebuild but just ran the binary if source code had not been modified.

### **$cargo check**
  This command quickly checks code to make sure it compiles but doesn't produce an executable.  
  **$cargo check** is much faster than **$cargo build** because it skips the step of producing an executable.

## Summary

- We can create project using ***cargo new***.
- We can build a project using ***cargo_build***.
- We can build and run a project in one step using ***cargo run***.
- We can build a project without producing a binary to check for errors using ***cargo check***.
- Instead of saving the result of the build in same directory as our code, Cargo stores it in the target/debug/ directory.

## Building for Release -

- To build Rust Project for final use, run the command ***$cargo build --release***.
- This tells the compiler to spend extra time optimizing your code so the final program runs much faster and takes up less than your testing versions.
- Once finished, your "production-ready" file will be waiting for you in the target/release/ folder.
