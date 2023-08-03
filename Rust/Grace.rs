/*comment*/

macro_rules! format_string {
	() => {
		r#"/*comment*/{}{}macro_rules! format_string {{{}{}() => {{{}{}{}r#{}{}{}#{}{}}};{}}}{}{}macro_rules! foo {{{}{}($($y:stmt;)*) => ({}{}{}fn main() {{{}{}{}{}$($y)*{}{}{}}}{}{}){}}}{}{}use std::fs::File;{}use std::io::Write;{}{}foo!{{{}{}let mut f = File::create("Grace_kid.rs").unwrap();{}{}let formatted_string = format!(format_string!(), '\n', '\n', '\n', '\t', '\n', '\t', '\t', '"', format_string!(), '"', '\n', '\t', '\n', '\n', '\n', '\n', '\t', '\n', '\t', '\t', '\n', '\t', '\t', '\t', '\n', '\t', '\t', '\n', '\t', '\n', '\n', '\n', '\n', '\n', '\n', '\n', '\t', '\n', '\t', '\n', '\t', '\n', '\n');{}{}f.write_all(formatted_string.as_bytes()).unwrap();{}}}{}"#
	};
}

macro_rules! foo {
	($($y:stmt;)*) => (
		fn main() {
			$($y)*
		}
	)
}

use std::fs::File;
use std::io::Write;

foo!{
	let mut f = File::create("Grace_kid.rs").unwrap();
	let formatted_string = format!(format_string!(), '\n', '\n', '\n', '\t', '\n', '\t', '\t', '"', format_string!(), '"', '\n', '\t', '\n', '\n', '\n', '\n', '\t', '\n', '\t', '\t', '\n', '\t', '\t', '\t', '\n', '\t', '\t', '\n', '\t', '\n', '\n', '\n', '\n', '\n', '\n', '\n', '\t', '\n', '\t', '\n', '\t', '\n', '\n');
	f.write_all(formatted_string.as_bytes()).unwrap();
}
