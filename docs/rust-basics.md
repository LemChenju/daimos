# Rust Basics (Quick Start)

## 1. The big ideas
- Ownership: each value has one owner.
- Borrowing: you can pass references without moving ownership.
- Lifetimes: the compiler checks references are valid.

## 2. Simple program
```rust
fn main() {
    let name = "world";
    println!("Hello, {}!", name);
}
```

## 3. Variables and mutability
```rust
let x = 5;        // immutable
let mut y = 10;   // mutable
y += 1;
```

## 4. Functions
```rust
fn add(a: i32, b: i32) -> i32 {
    a + b
}
```

## 5. Ownership and borrowing
```rust
fn takes_ownership(s: String) {
    println!("{}", s);
}

fn borrows(s: &str) {
    println!("{}", s);
}

fn main() {
    let a = String::from("hi");
    borrows(&a);        // borrow
    takes_ownership(a); // move
}
```

## 6. Structs and enums
```rust
struct User {
    name: String,
    is_admin: bool,
}

enum View {
    Menu,
    Note,
}
```

## 7. Common collections
```rust
let mut names: Vec<String> = Vec::new();
let mut map: std::collections::HashMap<String, i32> = std::collections::HashMap::new();
```

## 8. Error handling
```rust
fn read() -> Result<String, std::io::Error> {
    std::fs::read_to_string("notes/welcome.md")
}
```

## 9. Useful commands
- Build: `cargo build`
- Run: `cargo run`
- Check: `cargo check`
- Test: `cargo test`
