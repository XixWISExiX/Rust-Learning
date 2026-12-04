# Advanced Features

This chapter covers advanced topics that you might rarely come in contact with.

## Unsafe Rust

Rust doesn't enforce the compiler to work here. "Trust me, this code works".
This is needed for low-level systems programming such as interacting with Operating Systems.

Here are the things you can do in unsafe Rust that you can't do in Rust.
1. Deference a raw pointer
2. Call an unsafe function or method
3. Access or modify a mutable static variable
4. Implement an unsafe trait
5. Access fields of union s

The other things are things that the Rust compiler `still checks`

Ideally you want to keep unsafe blocks small and isolated so that when a memory error is encountered, the debug space is traceable and small.

Unsafe Rust supports raw pointers. Here are the differences between the normally supports smart pointers in Rust and the raw pointers supported by unsafe Rust: 
- Are allowed to ignore the borrowing rules by having both immutable and mutable pointers or multiple mutable pointers to the same location.
- Aren't guaranteed to point to valid memory.
- Are allowed to be null.
- Don't implement any automatic cleanup.

`extern` keyword is used for Rust code to talk to code that can communicate through C.

`global variables` are called `static variables` in Rust. Unlike consts though, immutable static variables they have a fixed address in memory.

To check unsafe code you can use `Miri`. Which is a dynamic tool that works at runtime. Miri requires a nightly build of Rust.

## Advanced Traits
Honestly just using the `type var`. Special kinds of polymorphism and cool ways to use impl, traits, and structs.

## Advanced Types
The main thing about advanced Types is:
- Types used via Alies
- Never Type `!` when a function will never return (the main examples are `continue`, `panic!`, and `loop` keywords).
- Dynamically Sized Types (handles types that sizes are not known at compile time)

## Advanced Functions and Closures
- `fn` type is the Function pointer and can be used as an argument in functions.
- You can return closures in a function and use handlers on them.

## Macros
There are 3 types of macros
1. `Custom #[derive] macros` that specify code added with the derive attribute used on structs and enums
2. `Attribute-like macros` that define custom attributes usable on any item
3. `Function-like macros` that look like function calls but operate on the tokens specified as their argument

Fundamentally, macros are a way of writing code that writes other code, which is known as metaprogramming. This code is expanded before it reaches the compiler meaning a macro can implement a trait on a given type.

Macro Crate
```bash
cargo new hello_macro --lib
cd hello_macro
cargo new hello_macro_derive --lib
```

Put the following content in `Cargo.toml` in the `hello_macro_derive` project
```bash
[lib]
proc-macro = true

[dependencies]
syn = "2.0"
quote = "1.0"
```

TLDR: look at the format of the hello_macro crate and adjust it as needed.



# Topics

- Unsafe Rust
- Advanced Traits
- Advanced Types
- Advanced Functions and Closures
- Macros

