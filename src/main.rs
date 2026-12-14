#[macro_export]
macro_rules! vect {
		( $($x: expr), * ) => {
			{
				let mut temp_vec = Vec::new();
				$(
					temp_vec.push($x);
				)*
				temp_vec
			}	
		};
}
fn main() {
	let a = vect![1,2,3,4];
	println!("{:?}", a);
}

