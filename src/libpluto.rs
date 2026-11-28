#![allow(non_camel_case_types)]
#![allow(non_snake_case)]
#![allow(dead_code)]

use std::ffi::{c_char, c_int, c_void};
use std::ptr;

#[repr(C)]
pub struct lua_State {
	next_gcobject: *const std::os::raw::c_void
}

pub type lua_Number = f64;

// Constants

pub const LUA_OK: c_int = 0;
pub const LUA_YIELD: c_int = 1;
pub const LUA_ERRRUN: c_int = 2;
pub const LUA_ERRSYNTAX: c_int = 3;
pub const LUA_ERRMEM: c_int = 4;
pub const LUA_ERRERR: c_int = 5;
pub const LUA_ERRFILE: c_int = 6;

pub const LUA_TNONE: c_int = -1;
pub const LUA_TNIL: c_int = 0;
pub const LUA_TBOOLEAN: c_int = 1;
pub const LUA_TLIGHTUSERDATA: c_int = 2;
pub const LUA_TNUMBER: c_int = 3;
pub const LUA_TSTRING: c_int = 4;
pub const LUA_TTABLE: c_int = 5;
pub const LUA_TFUNCTION: c_int = 6;
pub const LUA_TUSERDATA: c_int = 7;
pub const LUA_TTHREAD: c_int = 8;
pub const LUA_NUMTYPES: c_int = 9;

pub const LUA_MULTRET: c_int = -1;
pub const LUA_MINSTACK: c_int = 20;
pub const LUA_REGISTRYINDEX: c_int = -(i32::MAX / 2 + 1000);
pub const LUA_RIDX_GLOBALS: c_int = 2;
pub const LUA_RIDX_MAINTHREAD: c_int = 3;

pub const LUA_REFNIL: c_int = -1;
pub const LUA_NOREF: c_int = -2;

pub const LUA_GNAME: &[u8] = b"_G\0";
pub const LUA_LOADED_TABLE: &[u8] = b"_LOADED\0";
pub const LUA_PRELOAD_TABLE: &[u8] = b"_PRELOAD\0";
pub const LUA_FILEHANDLE: &[u8] = b"FILE*\0";

pub const LUA_OPADD: c_int = 0;
pub const LUA_OPSUB: c_int = 1;
pub const LUA_OPMUL: c_int = 2;
pub const LUA_OPMOD: c_int = 3;
pub const LUA_OPPOW: c_int = 4;
pub const LUA_OPDIV: c_int = 5;
pub const LUA_OPIDIV: c_int = 6;
pub const LUA_OPBAND: c_int = 7;
pub const LUA_OPBOR: c_int = 8;
pub const LUA_OPBXOR: c_int = 9;
pub const LUA_OPSHL: c_int = 10;
pub const LUA_OPSHR: c_int = 11;
pub const LUA_OPUNM: c_int = 12;
pub const LUA_OPBNOT: c_int = 13;
pub const LUA_OPEQ: c_int = 0;
pub const LUA_OPLT: c_int = 1;
pub const LUA_OPLE: c_int = 2;

pub const LUA_GCSTOP: c_int = 0;
pub const LUA_GCRESTART: c_int = 1;
pub const LUA_GCCOLLECT: c_int = 2;
pub const LUA_GCCOUNT: c_int = 3;
pub const LUA_GCCOUNTB: c_int = 4;
pub const LUA_GCSTEP: c_int = 5;
pub const LUA_GCISRUNNING: c_int = 6;
pub const LUA_GCGEN: c_int = 7;
pub const LUA_GCINC: c_int = 8;
pub const LUA_GCPARAM: c_int = 9;

// Raw C API

#[link(name = "plutostatic", kind = "static")]
unsafe extern "C" {
	pub fn luaL_newstate() -> *mut lua_State;
	pub fn luaL_openselectedlibs(L: *mut lua_State, load: c_int, preload: c_int);
	pub fn luaL_loadstring(L: *mut lua_State, s: *const c_char) -> c_int;
	pub fn luaL_loadbufferx(L: *mut lua_State, buff: *const c_char, sz: usize, name: *const c_char, mode: *const c_char) -> c_int;
	pub fn lua_callk(L: *mut lua_State, nargs: c_int, nresults: c_int, ctx: isize, k: *const c_void);
	pub fn lua_pcallk(L: *mut lua_State, nargs: c_int, nresults: c_int, errfunc: c_int, ctx: isize, k: *const c_void) -> c_int;
	pub fn lua_getglobal(L: *mut lua_State, name: *const c_char) -> c_int;
	pub fn lua_type(L: *mut lua_State, idx: c_int) -> c_int;
	pub fn lua_typename(L: *mut lua_State, tp: c_int) -> *const c_char;
	pub fn lua_pushnil(L: *mut lua_State);
	pub fn lua_pushstring(L: *mut lua_State, s: *const c_char) -> *const c_char;
	pub fn lua_pushlstring(L: *mut lua_State, s: *const c_char, len: usize) -> *const c_char;
	pub fn lua_pushinteger(L: *mut lua_State, n: c_int);
	pub fn lua_pushnumber(L: *mut lua_State, n: lua_Number);
	pub fn lua_pushboolean(L: *mut lua_State, b: c_int);
	pub fn lua_pushthread(L: *mut lua_State) -> c_int;
	pub fn lua_istrue(L: *mut lua_State, idx: c_int) -> c_int;
	pub fn lua_isinteger(L: *mut lua_State, idx: c_int) -> c_int;
	pub fn lua_isnumber(L: *mut lua_State, idx: c_int) -> c_int;
	pub fn lua_isstring(L: *mut lua_State, idx: c_int) -> c_int;
	pub fn lua_isuserdata(L: *mut lua_State, idx: c_int) -> c_int;
	pub fn lua_iscfunction(L: *mut lua_State, idx: c_int) -> c_int;
	pub fn lua_isyieldable(L: *mut lua_State) -> c_int;
	pub fn lua_toboolean(L: *mut lua_State, idx: c_int) -> c_int;
	pub fn lua_tolstring(L: *mut lua_State, idx: c_int, len: *mut usize) -> *const c_char;
	pub fn lua_tointegerx(L: *mut lua_State, idx: c_int, isnum: *mut c_int) -> c_int;
	pub fn lua_tonumberx(L: *mut lua_State, idx: c_int, isnum: *mut c_int) -> lua_Number;
	pub fn lua_version(L: *mut lua_State) -> lua_Number;
	pub fn lua_settop(L: *mut lua_State, idx: c_int);
	pub fn lua_absindex(L: *mut lua_State, idx: c_int) -> c_int;
	pub fn lua_checkstack(L: *mut lua_State, n: c_int) -> c_int;
	pub fn lua_rotate(L: *mut lua_State, idx: c_int, n: c_int);
	pub fn lua_copy(L: *mut lua_State, from: c_int, to: c_int);
	pub fn lua_arith(L: *mut lua_State, op: c_int);
	pub fn lua_rawequal(L: *mut lua_State, a: c_int, b: c_int) -> c_int;
	pub fn lua_compare(L: *mut lua_State, a: c_int, b: c_int, op: c_int) -> c_int;
	pub fn lua_setglobal(L: *mut lua_State, name: *const c_char);
	pub fn lua_newthread(L: *mut lua_State) -> *mut lua_State;
	pub fn lua_xmove(from: *mut lua_State, to: *mut lua_State, n: c_int);
	pub fn lua_closethread(L: *mut lua_State, from: *mut lua_State) -> c_int;
	pub fn lua_status(L: *mut lua_State) -> c_int;
	pub fn lua_resume(L: *mut lua_State, from: *mut lua_State, narg: c_int, nres: *mut c_int) -> c_int;
	pub fn lua_gettop(L: *mut lua_State) -> c_int;
	pub fn lua_pushvalue(L: *mut lua_State, idx: c_int);
	pub fn lua_concat(L: *mut lua_State, n: c_int);
	pub fn lua_len(L: *mut lua_State, idx: c_int);
	pub fn lua_stringtonumber(L: *mut lua_State, s: *const c_char) -> usize;
	pub fn luaL_ref(L: *mut lua_State, t: c_int) -> c_int;
	pub fn lua_rawgeti(L: *mut lua_State, t: c_int, n: c_int) -> c_int;
	pub fn lua_rawseti(L: *mut lua_State, t: c_int, n: c_int);
	pub fn lua_rawget(L: *mut lua_State, idx: c_int) -> c_int;
	pub fn lua_rawset(L: *mut lua_State, idx: c_int);
	pub fn luaL_unref(L: *mut lua_State, t: c_int, r: c_int);
	pub fn lua_next(L: *mut lua_State, idx: c_int) -> c_int;
	pub fn lua_createtable(L: *mut lua_State, narr: c_int, nrec: c_int);
	pub fn lua_gettable(L: *mut lua_State, idx: c_int) -> c_int;
	pub fn lua_settable(L: *mut lua_State, idx: c_int);
	pub fn lua_getfield(L: *mut lua_State, idx: c_int, k: *const c_char) -> c_int;
	pub fn lua_setfield(L: *mut lua_State, idx: c_int, k: *const c_char);
	pub fn lua_geti(L: *mut lua_State, idx: c_int, n: c_int) -> c_int;
	pub fn lua_seti(L: *mut lua_State, idx: c_int, n: c_int);
	pub fn lua_getmetatable(L: *mut lua_State, idx: c_int) -> c_int;
	pub fn lua_setmetatable(L: *mut lua_State, idx: c_int) -> c_int;
	pub fn lua_toclose(L: *mut lua_State, idx: c_int);
	pub fn lua_closeslot(L: *mut lua_State, idx: c_int);
	pub fn luaL_loadfilex(L: *mut lua_State, filename: *const c_char, mode: *const c_char) -> c_int;
	pub fn lua_close(L: *mut lua_State);

	pub fn luaL_getmetafield(L: *mut lua_State, obj: c_int, e: *const c_char) -> c_int;
	pub fn luaL_callmeta(L: *mut lua_State, obj: c_int, e: *const c_char) -> c_int;
	pub fn luaL_tolstring(L: *mut lua_State, idx: c_int, len: *mut usize) -> *const c_char;
	pub fn luaL_argerror(L: *mut lua_State, arg: c_int, extramsg: *const c_char) -> c_int;
	pub fn luaL_typeerror(L: *mut lua_State, arg: c_int, tname: *const c_char) -> c_int;
	pub fn luaL_checklstring(L: *mut lua_State, arg: c_int, l: *mut usize) -> *const c_char;
	pub fn luaL_optlstring(L: *mut lua_State, arg: c_int, def: *const c_char, l: *mut usize) -> *const c_char;
	pub fn luaL_checknumber(L: *mut lua_State, arg: c_int) -> lua_Number;
	pub fn luaL_optnumber(L: *mut lua_State, arg: c_int, def: lua_Number) -> lua_Number;
	pub fn luaL_checkinteger(L: *mut lua_State, arg: c_int) -> c_int;
	pub fn luaL_optinteger(L: *mut lua_State, arg: c_int, def: c_int) -> c_int;
	pub fn luaL_checkstack(L: *mut lua_State, sz: c_int, msg: *const c_char);
	pub fn luaL_checktype(L: *mut lua_State, arg: c_int, t: c_int);
	pub fn luaL_checkany(L: *mut lua_State, arg: c_int);
	pub fn luaL_newmetatable(L: *mut lua_State, tname: *const c_char) -> c_int;
	pub fn luaL_setmetatable(L: *mut lua_State, tname: *const c_char);
	pub fn luaL_testudata(L: *mut lua_State, ud: c_int, tname: *const c_char) -> *mut c_void;
	pub fn luaL_checkudata(L: *mut lua_State, ud: c_int, tname: *const c_char) -> *mut c_void;
	pub fn luaL_where(L: *mut lua_State, lvl: c_int);
	pub fn luaL_fileresult(L: *mut lua_State, stat: c_int, fname: *const c_char) -> c_int;
	pub fn luaL_execresult(L: *mut lua_State, stat: c_int) -> c_int;
	pub fn luaL_makeseed(L: *mut lua_State) -> c_int;
	pub fn luaL_len(L: *mut lua_State, idx: c_int) -> c_int;
	pub fn luaL_gsub(L: *mut lua_State, s: *const c_char, p: *const c_char, r: *const c_char) -> *const c_char;
	pub fn luaL_getsubtable(L: *mut lua_State, idx: c_int, fname: *const c_char) -> c_int;
	pub fn luaL_traceback(L: *mut lua_State, L1: *mut lua_State, msg: *const c_char, level: c_int);
	pub fn luaL_requiref(L: *mut lua_State, modname: *const c_char, openf: *const c_void, glb: c_int);
}

// C macros

pub unsafe fn luaL_openlibs(L: *mut lua_State) {
	unsafe { luaL_openselectedlibs(L, 1023, -1) }
}

pub unsafe fn luaL_checkstring(L: *mut lua_State, n: c_int) -> *const c_char {
	unsafe { luaL_checklstring(L, n, ptr::null_mut()) }
}

pub unsafe fn luaL_optstring(L: *mut lua_State, n: c_int, d: *const c_char) -> *const c_char {
	unsafe { luaL_optlstring(L, n, d, ptr::null_mut()) }
}

pub unsafe fn luaL_typename(L: *mut lua_State, i: c_int) -> *const c_char {
	unsafe { lua_typename(L, lua_type(L, i)) }
}

pub unsafe fn luaL_getmetatable(L: *mut lua_State, n: *const c_char) -> c_int {
	unsafe { lua_getfield(L, LUA_REGISTRYINDEX, n) }
}

pub unsafe fn luaL_loadfile(L: *mut lua_State, filename: *const c_char) -> c_int {
	unsafe { luaL_loadfilex(L, filename, ptr::null()) }
}

pub unsafe fn luaL_dofile(L: *mut lua_State, filename: *const c_char) -> c_int {
	unsafe {
		let status = luaL_loadfile(L, filename);
		if status != LUA_OK { status } else { lua_pcall(L, 0, LUA_MULTRET, 0) }
	}
}

pub unsafe fn luaL_dostring(L: *mut lua_State, s: *const c_char) -> c_int {
	unsafe {
		let status = luaL_loadstring(L, s);
		if status != LUA_OK { status } else { lua_pcall(L, 0, LUA_MULTRET, 0) }
	}
}

pub unsafe fn luaL_pushfail(L: *mut lua_State) {
	unsafe { lua_pushnil(L) }
}

pub unsafe fn luaL_argcheck(L: *mut lua_State, cond: bool, arg: c_int, extramsg: *const c_char) {
	if !cond {
		unsafe { luaL_argerror(L, arg, extramsg); }
	}
}

pub unsafe fn luaL_argexpected(L: *mut lua_State, cond: bool, arg: c_int, tname: *const c_char) {
	if !cond {
		unsafe { luaL_typeerror(L, arg, tname); }
	}
}

pub unsafe fn lua_call(L: *mut lua_State, nargs: c_int, nresults: c_int) {
	unsafe { lua_callk(L, nargs, nresults, 0, ptr::null()) }
}

pub unsafe fn lua_pcall(L: *mut lua_State, nargs: c_int, nresults: c_int, errfunc: c_int) -> c_int {
	unsafe { lua_pcallk(L, nargs, nresults, errfunc, 0, ptr::null()) }
}

pub unsafe fn lua_pop(L: *mut lua_State, n: c_int) {
	unsafe { lua_settop(L, -n - 1) }
}

pub unsafe fn lua_newtable(L: *mut lua_State) {
	unsafe { lua_createtable(L, 0, 0) }
}

pub unsafe fn lua_pushglobaltable(L: *mut lua_State) {
	unsafe { lua_rawgeti(L, LUA_REGISTRYINDEX, LUA_RIDX_GLOBALS); }
}

pub const fn lua_upvalueindex(i: c_int) -> c_int {
	LUA_REGISTRYINDEX - i
}

pub unsafe fn lua_tonumber(L: *mut lua_State, i: c_int) -> lua_Number {
	unsafe { lua_tonumberx(L, i, ptr::null_mut()) }
}

pub unsafe fn lua_tointeger(L: *mut lua_State, i: c_int) -> c_int {
	unsafe { lua_tointegerx(L, i, ptr::null_mut()) }
}

pub unsafe fn lua_tostring(L: *mut lua_State, i: c_int) -> *const c_char {
	unsafe { lua_tolstring(L, i, ptr::null_mut()) }
}

pub unsafe fn lua_isnil(L: *mut lua_State, n: c_int) -> bool {
	unsafe { lua_type(L, n) == LUA_TNIL }
}

pub unsafe fn lua_isboolean(L: *mut lua_State, n: c_int) -> bool {
	unsafe { lua_type(L, n) == LUA_TBOOLEAN }
}

pub unsafe fn lua_istable(L: *mut lua_State, n: c_int) -> bool {
	unsafe { lua_type(L, n) == LUA_TTABLE }
}

pub unsafe fn lua_isfunction(L: *mut lua_State, n: c_int) -> bool {
	unsafe { lua_type(L, n) == LUA_TFUNCTION }
}

pub unsafe fn lua_isnone(L: *mut lua_State, n: c_int) -> bool {
	unsafe { lua_type(L, n) == LUA_TNONE }
}

pub unsafe fn lua_isnoneornil(L: *mut lua_State, n: c_int) -> bool {
	unsafe { lua_type(L, n) <= 0 }
}
