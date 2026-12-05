
fn main() {
let vec = vec!["a", "b", "c"];
for (index, val) in vec.iter().enumerate() {
	println!("index {index} value {val}");
}
}