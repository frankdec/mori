use crate::compile::compile_once;

mod compile;
mod facts;
mod rules;
mod world;

fn main() {
    compile_once("./trees/main.typ");

    // let ir = Document::from(html);
    // let ref_elems = ir.select("data.mori-refelem");
    // for ref_elem in ref_elems.into_iter() {
    //     let referee = ref_elem.attr("data").unwrap().to_string();
    //     let mut path = PathBuf::from("./");
    //     path.set_file_name(&referee);
    //     path.set_extension("html");
    //     ref_elem.rename("a");
    //     ref_elem.set_attr("href", &path.to_string_lossy());
    // }
    // println!("{}", ir.html());
}
