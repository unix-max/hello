trait Iterator {
	type Item;
	fn next(&mut self) -> Option<Self::Item>;
}
struct Counter {
	count: u32
}
impl Iterator for Counter {
	type Item= u32;
	fn next(&mut self) -> Option<Self::Item> {
		if self.count <5 {
			self.count +=1;
			Some(self.count)
		} else {
			None
		}
	}
		
}
fn main() {
	let mut cn = Counter{count:0};
	println!("next count {}", cn.next().unwrap());
	println!("next count {}", cn.next().unwrap());
	println!("next count {}", cn.next().unwrap());
	println!("next count {}", cn.next().unwrap());
}

