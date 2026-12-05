use hello::{ Draw, Screen, Button, TextField};

struct SelectBox {
	pub width: u32,
	pub height: u32,
	pub options: Vec<String>,
}
impl Draw for SelectBox {
	fn draw(&self) {
			println!("SelectBox draw width: {}", self.width);
	}
}

fn main() {
	let screen = Screen {
		components: vec![
			Box::new(SelectBox {
				width: 35,
				height: 15,
				options: vec![
					String::from("Yes"),
					String::from("May be"),
					String::from("No"),
				]
			}),
			Box::new(Button {
				width: 35,
				height: 15,
				label: String::from("asddsa"),
			}),
			Box::new(TextField {
				width: 30,
				height: 10,
				text: String::from("your name"),
			}),
		//	Box::new(String::from("hi")), //Не реализует трейт Draw
		]
	};

	screen.run();
}