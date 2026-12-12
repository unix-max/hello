
fn main() {
	let x= 10;
	fn returns_closure() -> impl Fn(i32) -> i32 {
		|x| x+10
	}
	let a = returns_closure()(x);
	println!("a: {a}");
}
