use std::thread;
use std::sync::mpsc;
use std::time::Duration;
fn main() {
	let (tx, rx) = mpsc::channel();
	thread::spawn(move || {
		let vals = vec![
			String::from("Get"),
			String::from("more"),
			String::from("mfrom"),
			String::from("the"),
			String::from("thread 2"),
		];
		for val in vals {
			tx.send(val).unwrap();
			thread::sleep(Duration::from_secs(1));
		}
	});

	while let Ok(val) = rx.recv()  {
		println!("sending {val}")
	}
}