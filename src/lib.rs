#[unsafe(no_mangle)]
pub extern "C" fn call_from_c() {
	println!("Just called a rust function from C");
}