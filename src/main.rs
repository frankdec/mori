use std::{path::{Path, PathBuf}, sync::LazyLock};

use dom_query::Document;
use typst_html::{HtmlDocument, HtmlOptions};
use typst_kit::{
    downloader::SystemDownloader,
    files::{FileStore, FsRoot, SystemFiles},
    packages::SystemPackages,
};

use crate::world::SystemWorld;

mod compile;
mod rules;
mod world;
mod facts;

static ROOT: LazyLock<&Path> = LazyLock::new(|| Path::new("./trees/"));

fn main() {
    let files = {
        let pkg = SystemPackages::new(SystemDownloader::new("pkg"));
        let sys_files = SystemFiles::new(FsRoot::new(ROOT.to_path_buf()), pkg);
        FileStore::new(sys_files)
    };

    let world = SystemWorld::new("./trees/main.typ", files).unwrap();

    let doc = typst::compile::<HtmlDocument>(&world).output.unwrap();
    let html = typst_html::html(&doc, &HtmlOptions { pretty: true }).unwrap();

    std::fs::write("./ir/main.html", html.as_bytes()).unwrap();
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
