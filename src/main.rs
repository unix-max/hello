struct _Point {
	x: i32,
	y: i32,
	z: i32
}
fn main() {
	let num:Option<i32> = Some(5);
	let a  = match num {
		Some(x) if x %2 == 0 => println!("The number {x} is even"),
		Some(x) => println!("The number {x} is odd"),
		None => ()
	};
	println!("{a:?}");

let x:Option<i32> = Some(5);
let y = 5;
	 match num {
			Some(50) => println!("x=50"),
			Some(n) if n==y => println!("Matched y = n = {n}"),
			_ => println!("default case x= {x:?}")
		
	};
	println!("x = {x:?}, y={y}");

	let x = 4;
	let y = false;

	match x {
		2| 4| 5| 6 if y => println!("yes !"),
		_ => println!("No")
			
	}

}
