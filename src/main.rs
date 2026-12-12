type Thrunk = Box<dyn Fn() + Sync + 'static>;
fn main() {
	let f: Thrunk = Box::new(|| println!("hi!"));
	let f1 = use_long_type(f);
	
	
}
fn use_long_type(f: Thrunk) -> Thrunk {
	f();
	f	
	}