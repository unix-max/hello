use hello::{ Post };


fn main() {
	let mut post = Post::new();

	post.add_text("I ata a salad for lunch today");
	assert_eq!("", post.content());

	post.request_review();
	assert_eq!("", post.content());

	post.approve();
	assert_eq!("I ata a salad for lunch today", post.content());
	println!("post {}", post.content());
}