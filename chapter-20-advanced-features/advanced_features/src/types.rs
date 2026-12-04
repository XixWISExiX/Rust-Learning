use std::fmt;
use std::io::Error;

pub fn run() {
    println!("types");

    // NOTE: This is Rust's version of a type alias in action.
    // This is useful if the given type is a long one.
    type Kilometers = i32;

    let x: i32 = 5;
    let y: Kilometers = 5;

    println!("x + y = {}", x + y);

    let guess = "67";
    //let guess = "67e"; // procs the gone_forever func
    let guess: u32 = match guess.trim().parse() {
        Ok(num) => num,
        Err(_) => gone_forever(),
    };

    generic("Dog");
    generic(67);
    generic(vec![1, 2, 3]);
}

// NOTE: Type alias usage applied to Result.
type Result<T> = std::result::Result<T, std::io::Error>;

pub trait Write {
    fn write(&mut self, buf: &[u8]) -> Result<usize>;
    //fn write(&mut self, buf: &[u8]) -> Result<usize, Error>;
    fn flush(&mut self) -> Result<()>;
    //fn flush(&mut self) -> Result<(), Error>;

    fn write_all(&mut self, buf: &[u8]) -> Result<()>;
    //fn write_all(&mut self, buf: &[u8]) -> Result<(), Error>;

    fn write_fmt(&mut self, fmt: fmt::Arguments) -> Result<()>;
    //fn write_fmt(&mut self, fmt: fmt::Arguments) -> Result<(), Error>;
}

// NOTE: '!' here is the never type. Never
fn gone_forever() -> ! {
    loop {
        println!("YOU ARE STUCK HERE FOREVER!");
    }
}

// NOTE: Dynamically Sized Types
// fn generic<T>(t: T) {} // Is same format as function header

fn generic<T: Sized>(t: T) {
    println!("Dynamic Sized Func input Test");
}

// NOTE: for types that don't have a known size at compile time.
//fn generic<T: ?Sized>(t: T) {}
