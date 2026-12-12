use std::fmt::Debug;
fn add_one(x: i32) -> i32{
	x + 1
}
type FnAddOne = fn(i32) -> i32;

fn do_twice(f: FnAddOne, arg: i32 ) -> i32 {
	f(arg) + f(arg)
}
#[derive(Debug)]
enum Status {
	Value(u32),
	Stop
}

fn main() {
	let arg = 5;
	let a = do_twice(add_one, arg);
	println!("do_twice of add_one = {}", a);

	{
		let nums = vec![1, 2, 3, 4];
		let list_of_string:  Vec<String> =
			nums.iter().map(|x| x.to_string()).collect();
			println!("{:?}", list_of_string);
	}
	{
		let nums = vec![1, 2, 3, 4];
		let list_of_string:  Vec<String> =
			nums.iter().map(ToString::to_string).collect();
			println!("{:?}", list_of_string);
	}
	{
		let list_of_status: Vec<Status> = (0u32..20).map(Status::Value).collect();
		println!("{:?}",list_of_status);
	}
}
