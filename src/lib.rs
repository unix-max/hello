pub mod wrong {
	use std::fmt;
  use std::io::Error;

	pub trait Write {
		fn write(&mut self, buf: &[u8]) -> Result<usize, Error>;
		fn flush(&mut self) -> Result<(), Error>;

		fn write_all(&mut self, buf: &[u8]) -> Result<usize, Error>;
		fn flush_all(&mut self, fmt: fmt::Arguments) -> Result<(), Error>;
	}
}

pub mod right {
	use std::fmt;

	type Result<T> = std::result::Result<T, std::io::Error>;

	pub trait Write {
		fn write(&mut self, buf: &[u8]) -> Result<usize>;
		fn flush(&mut self) -> Result<()>;

		fn write_all(&mut self, buf: &[u8]) -> Result<usize>;
		fn flush_all(&mut self, fmt: fmt::Arguments) -> Result<()>;
	}
}