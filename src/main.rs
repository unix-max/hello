struct Point {
	x: i32,
	y: i32
}
fn main() {
	{
	let p = Point {x: 10, y: 12};
	let Point {x:a, y: b} = p;
	println!("x={a}, y={b}");
	let Point{x, y} = p;
	println!("x={x}, y={y}");
}
{
	let p = Point {x: 10, y: 12};
	match p {
		Point { x, y:0 } => println!("On the x axis in {x}"),
		Point { x:0, y } => println!("On the y axis in {y}"),
		Point { x, y } => println!("on neither axis on {x}, {y}"),
	}
}
	
}
