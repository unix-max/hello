use std::io;

fn main() {
println!("Игра в загадки");
//----
    loop {
        println!("Введите число");
        let mut guess = String::new();
        
        io::stdin()
            .read_line(&mut guess)
            .expect("Ошибка чтения строки");

        let guess:u32 = match guess.trim().parse() {
            Ok(num) => num,
            Err(_) => continue, //This is return of never type 
        };
				println!("Your number s {guess}");
				break; //This is not of never type 
			}
}
/*
impl<T> Option<T> {
	pub fn unwrap(self) -> T {
		match self {
			Some(val) => val,
			None => panic!("called Option unwrap of None value"), panic return newer type
		}
	}
}
*/

