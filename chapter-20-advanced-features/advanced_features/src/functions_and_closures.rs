pub fn run() {
    println!("functions_and_closures");
    function_pointer();
    return_closures();
}

fn add_one(x: i32) -> i32 {
    x + 1
}

// NOTE: Function pointer usage 'fn' type
fn do_twice(f: fn(i32) -> i32, arg: i32) -> i32 {
    f(arg) + f(arg)
}

enum Status {
    Value(u32),
    Stop,
}


fn function_pointer() {
    // Function passed from pointer
    let answer = do_twice(add_one, 5);
    println!("The answer is: {answer}");

    let list_of_numbers = vec![1, 2, 3];

    // Closure usage
    //let list_of_numbers = Vec<String> =
    //    list_of_numbers.iter().map(|i| i.to_string()).collect();

    // Function pointer usage
    let list_of_strings: Vec<String> =
        list_of_numbers.iter().map(ToString::to_string).collect();

    // NOTE: enums are a form of function pointer usage under the hood.
    let list_of_statuses: Vec<Status> = (0u32..20).map(Status::Value).collect();
}

fn returns_closure() -> Box<dyn Fn(i32) -> i32> {
    Box::new(|x| x + 1)
}

fn returns_initialized_closure(init: i32) -> Box<dyn Fn(i32) -> i32> {
    Box::new(move |x| x + init)
}

fn return_closures() {
    let handlers = vec![returns_closure(), returns_initialized_closure(123)];
    for handler in handlers {
        let output = handler(7);
        println!("{output}");
    }
}
