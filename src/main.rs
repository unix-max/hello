use std::{
	fs,
	io::{BufReader, prelude::*},
	net::{TcpListener, TcpStream}
};


fn main() {
	let listener = TcpListener::bind("127.0.0.1:7878").unwrap();
	for stream in listener.incoming() {
		let stream = stream.unwrap();
		handle_connection(stream);
	}
}

fn handle_connection(mut stream: TcpStream) {
	let buf_reader = BufReader::new(&stream);
	let reg_line = buf_reader.lines().next().unwrap().unwrap();

	let (status_line, file_name) = if reg_line == "GET / HTTP/1.1" {
		("HTTP/1.1 200 OK", "index.html")
	} else {
		("HTTP/1.1 404 NOT FOUND", "404.html")
	};
	
		let contents = fs::read_to_string(file_name).unwrap();
		let len = contents.len();
		let response = format!(
			"{status_line}\r\nContent-Length: {len}\r\n\r\n{contents}"
		);
		println!("{response}");
		stream.write_all(response.as_bytes()).unwrap();
	


	// let http_request: Vec<_> = buf_reader
	// 	.lines()
	// 	.map(|result| result.unwrap())
	// 	.take_while(|line| !line.is_empty())
	// 	.collect();
	//println!("Request {:#?}", http_request);
	
}