use hello_macro::HelloMacro;
use hello_macro_derive::HelloMacro;


pub fn run() {
    println!("macros");
    let v: Vec<u32> = vec![1, 2, 3];
    derive_macro_example();
}

#[macro_export]
macro_rules! vec {
    ( $( $x:expr ),* ) => {
        {
            let mut temp_vec = Vec::new();
            $(
                temp_vec.push($x);
            )* // NOTE: Runs through all the args
            temp_vec
        }
    };
}

// NOTE: This is the code that will replace the above meta code.
//{
//    let mut temp_vec = Vec::new();
//    temp_vec.push(1);
//    temp_vec.push(2);
//    temp_vec.push(3);
//    temp_vec
//}

#[derive(HelloMacro)]
struct Pancakes;

fn derive_macro_example() {
    Pancakes::hello_macro();

    // NOTE: What is happening under the hood of our custom macro
    //DeriveInput {
    //    // --snip--

    //    ident: Ident {
    //        ident: "Pancakes",
    //        span: #0 bytes(95..103)
    //    },
    //    data: Struct(
    //        DataStruct {
    //            struct_token: Struct,
    //            fields: Unit,
    //            semi_token: Some(
    //                Semi
    //            )
    //        }
    //    )
    //}
}

// NOTE: This as an attribute macro, attribute here is "/"
//#[route(GET, "/")]
// Under the hood
//pub fn route(attr: TokenStream, item: TokenStream) -> TokenStream {

    
// NOTE: This as an function-like macro, where it's parsing sql like code in this example
//let sql = sql!(SELECT * FROM posts WHERE id=1);
// Under the hood
//pub fn sql(input: TokenStream) -> TokenStream {

