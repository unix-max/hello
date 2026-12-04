use std::time::Duration;
use std::pin::{Pin, pin};

fn main() {
	trpl::block_on(async {
		
		let (tx, mut rx) = trpl::channel();
		let tx1 = tx.clone();
		let tx1_fut =pin!(async move {
			let vals = vec![
			String::from("Hi"),
			String::from("from"),
			String::from("the"),
			String::from("future"),
		];
			for val in vals  {
				tx1.send(val).unwrap();
				trpl::sleep(Duration::from_millis(500)).await;
			}
		});
	
		let rx_fut = pin!(async {
			while let Some(value) = rx.recv().await {
				println!("recived {value}");
			}
		});

		let tx_fut = pin!(async move {
			let vals = vec![
			String::from("More"),
			String::from("message"),
			String::from("for"),
			String::from("you"),
		];
			for val in vals  {
				tx.send(val).unwrap();
				trpl::sleep(Duration::from_millis(1500)).await;
			}
		});
		let futures: Vec<Pin<&mut dyn Future<Output = ()>>> = vec![tx1_fut, tx_fut, rx_fut];
		trpl::join_all(futures).await;
		
	});
}