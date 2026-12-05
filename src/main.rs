
fn main() {
	let location = (10, 20);
	print_coordinates(&location);
}

fn print_coordinates(&(x, y): &(i32, i32)) {
	println!("curent location ({x}, {y})");
}