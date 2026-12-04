use std::{thread, time::Duration};

fn main() {
	trpl::block_on(async {
		let a = async {
			println!(" a started");
			slow("a", 30);
			slow("a", 20);
			slow("a", 50);
			slow("a", 550);
			trpl::sleep(Duration::from_millis(50)).await;
			println!("a stoped")
		};

	let b = async {
			println!(" b started");
			slow("b", 30);
			slow("b", 20);
			slow("b", 50);
			slow("b", 650);
			trpl::sleep(Duration::from_millis(50)).await;
			println!("b stoped")
		};
	trpl::select(a, b).await;
		
	});
}

fn slow(name: &str, ms: u64) {
	thread::sleep(Duration::from_millis(ms));
	println!("'name' {name} run for {ms} ms");
}