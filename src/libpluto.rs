#![allow(non_camel_case_types)]

#[repr(C)]
pub struct lua_State {
	next_gcobject: *const std::os::raw::c_void
}

#[link(name = "plutostatic", kind = "static")]
unsafe extern "C" {
	pub fn luaL_newstate() -> *mut lua_State;
}
