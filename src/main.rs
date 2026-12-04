use std::{thread, time::Duration};

fn main() {
	trpl::block_on(async {
		let one_ms = Duration::from_millis(1);
		let a = async {
			println!(" a started");
			slow("a", 30);
			trpl::sleep(one_ms).await;
			slow("a", 20);
			trpl::sleep(one_ms).await;
			slow("a", 50);
			trpl::sleep(one_ms).await;
			slow("a", 550);
			trpl::sleep(Duration::from_millis(50)).await;
			println!("a stoped")
		};

	let b = async {
			println!(" b started");
			slow("b", 30);
			trpl::sleep(one_ms).await;
			slow("b", 20);
			trpl::sleep(one_ms).await;
			slow("b", 50);
			trpl::sleep(one_ms).await;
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