
fn main() {
	let favorite_color:Option<&str> = None;
	let is_tuesday = false;
	let age:Result<u8, _> = "34".parse();
	if let Some(color) = favorite_color {
		println!("Using uour avorite color {color} as background");
	} else if is_tuesday {
		println!("Tuesday is green day!");
	} else if let Ok(age) = age {
		if age > 30 {
			println!("Using purple as background color");
		} else {
			println!("Using orange as background color");
		}
	} else {
		println!("Using blue as background color");
	}
}