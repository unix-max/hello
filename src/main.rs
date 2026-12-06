struct Point {
	x: i32,
	y: i32,
	z: i32
}
fn main() {
	let p = Point {x: 10, y: 12, z: 10};
	match p {
		Point { x, ..} => println!("x is {x}")
	}
	let nambers = (12, 10, 11, 24, 45, 2);
	match nambers {
		(first, .., last) => println!("first: {first}, last: {last}"),
		//( .., second,..) => println!("second: {second}"),
	}
}
