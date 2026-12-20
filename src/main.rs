use hello_macro::HelloMacro;
use hello_macro_derive::HelloMacro;

#[derive(HelloMacro)]
struct Pancakes {}

fn main() {
	 Pancakes::hello_macro();
}



// fn return_init_closure(init: i32) -> impl Fn(i32) -> i32 {
// 	move |x| x+init
// }