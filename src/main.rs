use std::thread;
use std::sync::{Mutex };
use std::time::Duration;

fn main() {
	let m = Mutex::new(0);
	
	{
		let mut num = m.lock().unwrap();
		*num +=10;
	}
	println!("Mutex = {m:?}");

	let num = *m.lock().unwrap();
	
	println!("m = {}", num);
}