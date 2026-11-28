#![allow(non_camel_case_types)]

#[repr(C)]
struct lua_State {
	next_gcobject: *const std::os::raw::c_void
}

#[link(name = "pluto", kind = "static")]
unsafe extern "C" {
	fn luaL_newstate() -> *mut lua_State;
}

fn main() {
	unsafe {
		println!("{:p}", luaL_newstate());
	}
}
