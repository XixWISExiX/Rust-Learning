use std::slice;


pub fn run() {
    println!("unsafe_rust");
    normal_rust();
    safe_fn_with_unsafe_code();
    extern_usage_and_static_vars();
}



fn normal_rust() {
    // Usually there is no reason to run code like this, but it is possible.
    let address = 0x012345usize;
    let r = address as *const i32;

    // NOTE: This is allowed, just can't dereference the pointers.
    let mut num = 5;
    let r1 = &raw const num;
    let r2 = &raw mut num;

    // You dereference the raw pointers inside a unsafe block.
    unsafe {
        println!("r1 is: {}", *r1);
        println!("r2 is: {}", *r2);
        dangerous_fn(); // unsafe function must be called in an unsafe block.
    }
}

unsafe fn dangerous_fn() {}

fn safe_fn_with_unsafe_code() {
    let mut v = vec![1, 2, 3, 4, 5, 6];

    let r = &mut v[..];

    let (a, b) = r.split_at_mut(3);

    assert_eq!(a, &mut [1, 2, 3]);
    assert_eq!(b, &mut [4, 5, 6]);
    

    // NOTE: This would crash when the slice is used. This is because this code takes
    // an arbitrary memory location and creates a slice 10,000 items long.
    //let address = 0x01234usize;
    //let r = address as *mut i32;
    //let values: &[i32] = unsafe { slice::from_raw_parts_mut(r, 10000) };

}

fn split_at_mut(values: &mut [i32], mid: usize) -> (&mut [i32], &mut [i32]) {
    let len = values.len();
    let ptr = values.as_mut_ptr();

    assert! (mid <= len);

    // NOTE: Rust doesn't understand that we have 2 different borrowers borrowing from two different parts of the vector.
    //(&mut values[..mid], &mut values[mid..])

    unsafe {
        (
            slice::from_raw_parts_mut(ptr, mid),
            slice::from_raw_parts_mut(ptr.add(mid), len - mid),
        )
    }
}


// NOTE: extern keyword facilities the creation and use of the Foreign Function Interface (FFI)
// Example: integration with the abs function from the C standard library
unsafe extern "C" {
    safe fn abs(input: i32) -> i32; // NOTE: safe marks function as safe, this should be evaluated carefully though.
}

#[unsafe(no_mangle)]
pub extern "C" fn call_from_c() {
    println!("Just called a Rust function from C!");
}

static HELLO_WORLD: &str = "Hello, world";
static mut COUNTER: u32 = 0;

unsafe fn add_to_count(inc: u32) {
    unsafe {
        COUNTER += inc;
    }
}

fn extern_usage_and_static_vars() {
    // NOTE: C to Rust fn call
    println!("Absolute value of -3 according to C: {}", abs(-3));

    // NOTE: Rust to C fn call
    call_from_c();

    println!("static value is: {}", HELLO_WORLD);

    unsafe {
        // SAFETY: This is only called from a single thread.
        add_to_count(3);
        println!("COUNTER: {}", *(&raw const COUNTER)); // used to get value of mutable static variable
    }
}

// NOTE unsafe traits

unsafe trait Foo {
    //methods go here
}

unsafe impl Foo for i32 {
    //method implementations go here
}

// NOTE: to access fields in a union (C object), you must do so in an unsafe block
