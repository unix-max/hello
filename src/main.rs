enum Message {
	Hello {id: i32}
	
}
fn main() {
	let msg = Message::Hello { id: 5 };
	match msg {
		Message::Hello { id: id_c @ 3..=7} => println!("Message id {id_c}"),
		Message::Hello { id: 8..12} => println!("found an id in another range"),
		Message::Hello { id} => println!("found some ather id {id}"),
	}

}
