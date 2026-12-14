
fn main() {
	let handlers = vec![return_closure(),
	 return_sec_closure(),
	 //return_init_closure(123)
	 ];
	for handler in handlers {
		let output = handler(5);
		println!("{output}");
	}
}

fn return_closure() -> Box<dyn Fn(i32) -> i32> {
	Box::new(|x| x+1)
}

fn return_sec_closure() -> Box<dyn Fn(i32) -> i32> {
	Box::new(|x| x+1)
}

// fn return_init_closure(init: i32) -> impl Fn(i32) -> i32 {
// 	move |x| x+init
// }