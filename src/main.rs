
fn main() {
	//unsafe { abs is safe
		println!("absolut value of -3 from c {}", abs(-3));
	//}

}

unsafe extern "C" {
	safe fn abs(input: i32) -> i32;
}