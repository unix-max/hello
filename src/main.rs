use std::fmt::Debug;
trait Info: Debug {
	fn info(&self);
}
#[derive(Debug)]
struct User {
	id: u32,
	name: String,
}
impl Info for User {
	fn info(&self) {
			println!("User {} have id {}", self.name, self.id);
	}
}

fn main() {
	let user = "max";
	mss(user);
	let ar = [1,2,3,];
	let slice: &[i32] = &ar;
	mss(slice);
	let chars = ['a','b'];
	let ch: &[char] = &chars;
	mss(ch);

	let max = User {id: 1, name: String::from("Max")};
	mss(&max); //max Sized

	let max1: &dyn Info  = &max;
	mss(max1); //max1 !Sized

}

fn mss<T: Debug + ?Sized>(val: &T) {
	println!("{:?}", val)
}
