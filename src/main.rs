use std::time::Duration;

fn main() {
	trpl::block_on(async {
		let fut1 = async {
			for i in 0..10 {
				println!("hi number {i} from first task");
				trpl::sleep(Duration::from_millis(500)).await;
			}
		};
		//fut1.await;
		let fut2 = async {
			for i in 1..5 {
			println!("hi number {i} from main task");
			trpl::sleep(Duration::from_millis(500)).await;
			}
		};
		//fut2.await;
		trpl::join(fut1, fut2).await;
	});
}