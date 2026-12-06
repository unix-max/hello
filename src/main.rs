
fn main() {
	let x = 5;
	match x {
		1 => println!("one"),
		2 => println!("two"),
		_ => println!("other") 
			
	};

	{
		let x= Some(5);
		let y = 10;

		match x {
			Some(50) => println!("x=50"),
			Some(y) => println!("y = {y}"),
			_ => println!("default case x= {x:?}")
				
		}
		println!("x = {x:?}, y={y}");
	}
	{
		let x=4;

		match x {
			2 | 4 => println!("two ore four"),
			_ => println!("Something else")
				
		}
		
	}
}
