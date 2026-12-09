
struct Human;

trait Pilot {
	fn fly(&self);
}
trait Wizard {
	fn fly(&self);
}
impl Pilot for Human {
	fn fly(&self) {
		println!("Tis is your captan speaking");
	}		
}
impl Wizard for Human {
	fn fly(&self) {
		println!("Up!");
	}
}
impl Human {
	fn fly(&self) {
		println!("Hello from Human");
	}
}

fn main() {
	let person = Human;
	person.fly();
	Pilot::fly(&person);
	Wizard::fly(&person);
}
