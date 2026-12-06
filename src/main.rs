enum Color {
	Rgb(u8, u8, u8),
	Hsv(i32, i32, i32),
}
enum Message {
	Quit,
	Move {x: i32, y: i32},
	Write(String),
	ChangeColor(Color),
	Siat(i32)
}
fn main() {
	let msg = Message::ChangeColor(Color::Rgb(0, 160, 2));
	match &msg {
		Message::Quit => println!("The quit variant has no data destructure"),
		Message::Move { x, y } => println!("Move in to x derection {x} and y derection {y}"),
		Message::Write(txt) => println!("This message {txt}"),
		Message::ChangeColor(c) => {
			match c {
				Color::Rgb(r,g ,b ) => println!("Change color to red {r}, green {g}, blue {b}"),
				Color::Hsv(h,s ,v ) => println!("Change color to h {h}, s {s}, v {v}")
			}
		}
		_ => println!("Something else")
			
	}
	match msg {
		Message::ChangeColor(Color::Rgb(r, g,b )) => println!("Change color to red {r}, green {g}, blue {b}"),
		Message::ChangeColor(Color::Hsv(h,s ,v )) => println!("Change color to h {h}, s {s}, v {v}"),
			_ => println!("Something else")
			
	}
	
}
