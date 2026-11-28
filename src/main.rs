mod libpluto;
use libpluto::*;

fn main() {
	unsafe {
		println!("{:p}", luaL_newstate());
	}
}
