mod libpluto;

fn main() {
	let state = libpluto::State::new().unwrap();
	state.openlibs();
	state.loadstring(c"print(\"Hello from Pluto via Rust!\")").unwrap();
	state.call(0, 0).unwrap();
}
