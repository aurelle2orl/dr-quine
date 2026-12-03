/*Outside comment*/

macro_rules! format_string {
	() => {
		r#"/*Outside comment*/{}{}macro_rules! format_string {{{}{}() => {{{}{}{}r#{}{}{}#{}{}}};{}}}{}{}fn another_function() {{{}{}println!(format_string!(), '\n', '\n', '\n', '\t', '\n', '\t', '\t', '"', format_string!(), '"', '\n', '\t', '\n', '\n', '\n', '\n', '\t', '\n', '\n', '\n', '\n', '\t', '\n', '\t', '\n');{}}}{}{}fn main() {{{}{}/*Inside comment*/{}{}another_function();{}}}"#
	};
}

fn another_function() {
	println!(format_string!(), '\n', '\n', '\n', '\t', '\n', '\t', '\t', '"', format_string!(), '"', '\n', '\t', '\n', '\n', '\n', '\n', '\t', '\n', '\n', '\n', '\n', '\t', '\n', '\t', '\n');
}

fn main() {
	/*Inside comment*/
	another_function();
}
