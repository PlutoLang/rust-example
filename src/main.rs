#![allow(non_snake_case)] // L

mod libpluto;
use libpluto::*;

fn main() {
	unsafe {
		let L = luaL_newstate();
		luaL_openlibs(L);
		luaL_loadstring(L, c"print(\"Hello from Pluto via Rust!\")".as_ptr());
		lua_callk(L, 0, 0, 0, std::ptr::null());
		lua_close(L);
	}
}
