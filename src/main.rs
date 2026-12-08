static HELLO_WORLD: &str = "Hello world";
static mut COUNTER: u32 = 0;
fn main() {
	//unsafe { abs is safe
		println!("Global static value is {HELLO_WORLD}");
	//}

	unsafe {
		add_to_counter(10);
		//SAFATY This is only called from 1 tread in main
		println!("COUNTER {}", *(&raw const COUNTER));
	}
}

unsafe fn add_to_counter(inc: u32) {
	unsafe {
		COUNTER += inc;
	}
}