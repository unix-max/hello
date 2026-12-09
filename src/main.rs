use std::ops::Add;

#[derive(Debug, Copy, Clone, PartialEq)]
struct Millimeters(u32);
struct Meters(u32);

impl Add<Meters> for Millimeters {
	type Output = Millimeters;
	fn add(self, rhs: Meters) -> Self::Output {
		Millimeters(self.0 + rhs.0 *1000 )
	}
}
impl Add for Millimeters {
	type Output = Millimeters;
	fn add(self, rhs: Self) -> Self::Output {
		Millimeters(self.0 + rhs.0  )
	}
}

fn main() {
	let me = Meters(1);
	let mm = Millimeters(234);
	let nm = mm + me;
	let a = mm + mm;
	println!("Summ {nm:?}");
	println!("Summ {a:?}");
}
