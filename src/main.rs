struct _Point {
	x: i32,
	y: i32
}
fn main() {
	let _x = 5;
	let y = 10;
	println!("y = {y},");

	let s = Some(String::from("Hello !"));
	if let Some(_) = s {
			println!("found a string")
	}
	println!("{s:?}");
}
