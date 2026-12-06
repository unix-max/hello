struct Point {
	x: i32,
	y: i32
}
fn main() {
	let (feet, inches, Point { x, y }) = (3,10, Point {x: 12, y: 15});
	foo(10,12);
	
	let mut setting_value = Some(5);
	let mut new_setting_value = Some(9);

	match (setting_value, new_setting_value) {
		(Some(_), Some(_)) => println!("Can`t overide existing custom value"),
		_ => setting_value = new_setting_value
			
	}
	let numbers = (1,2,3,4,5,6);
	let (first, _, third, _, fifth, _) = numbers;
	println!("Some nambers first: {first}, third: {third}, fifth: {fifth}");
}
fn foo(_:i32, y:i32) {
	println!("This code uses only y paramets {y}");
}