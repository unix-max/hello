
fn main() {

	{
		let x=6;

		match x {
			1..=6 => println!("one to 6"),
			_ => println!("Something else")
				
		}
		
	}
	{
		let x='k';

		match x {
			'a'..='j' => println!("early ASCII letter"),
			'k'..='z' => println!("late ASCII latter"),
			_ => println!("Something else")
				
		}
		
	}
}
