
fn main() {
	let a = Some(5);
	let b = match a {
		Some(x) => x,
		None => 0
	};
	println!("this is {b}, {a:?}");

	let (a, b, c) = (10, 20, 30);
	println!("a={a}, b={b} c={c}");
	let (d, _, ..) = (10, 20, 30);
	println!("d={d},");
}