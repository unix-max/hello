
fn main() {
	let mut num = 5;
	let r1 = &raw const num;
	let r2 = &raw mut num;
	unsafe {
		println!("r1 is {r1:?}, {}", *r1);
		println!("r2 + 5 is {r2:?}, {}", *r2 +5);
	}
	let address = 0x12348usize;
	let _r = address as *const i32;
	unsafe { dangerouse();}
	
unsafe fn dangerouse() {
	let mut num = 5;
	let r2 = &raw mut num;
	unsafe {
		println!("r2 + 5 is {r2:?}, {}", *r2 +5);
	}
	
}
}
