use std::slice;
fn main() {
	let mut v = vec![1, 2, 3, 4, 5, 6];
	let r = &mut v;
	let (a, b) = split_at_mut(r, 3);
	println!("a: {a:?}, b: {b:?}");
	unsafe {
		let sl = slice::from_raw_parts_mut(v.as_mut_ptr(), 100);
		println!(" undefined behavior {sl:?}")
	}
}

fn split_at_mut(values: &mut [i32], mid: usize) -> (&mut [i32], &mut [i32]) {
	let len = values.len();
	let ptr = values.as_mut_ptr();
	assert!(mid <= len);
	unsafe {
		(
		slice::from_raw_parts_mut(ptr, mid),
		slice::from_raw_parts_mut(ptr.add(mid), len - mid)
		)
	}

}