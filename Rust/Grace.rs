/*comment*/

macro_rules! format_string {
	() => {
		r#"/*comment*/{}{}macro_rules! format_string {{{}{}() => {{{}{}{}r#{}{}{}#{}{}}};{}}}{}{}macro_rules! foo {{{}{}($($y:stmt;)*) => ({}{}{}fn main() {{{}{}{}{}$($y)*{}{}{}}}{}{}){}}}{}{}foo!{{{}{}println!(format_string!(), '\n', '\n', '\n', '\t', '\n', '\t', '\t', '"', format_string!(), '"', '\n', '\t', '\n', '\n', '\n', '\n', '\t', '\n', '\t', '\t', '\n', '\t', '\t', '\t', '\n', '\t', '\t', '\n', '\t', '\n', '\n', '\n', '\n','\t', '\n');{}}}"#
	};
}

macro_rules! foo {
	($($y:stmt;)*) => (
		fn main() {
			$($y)*
		}
	)
}

foo!{
	println!(format_string!(), '\n', '\n', '\n', '\t', '\n', '\t', '\t', '"', format_string!(), '"', '\n', '\t', '\n', '\n', '\n', '\n', '\t', '\n', '\t', '\t', '\n', '\t', '\t', '\t', '\n', '\t', '\t', '\n', '\t', '\n', '\n', '\n', '\n','\t', '\n');
}
