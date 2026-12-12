use std::path::{Path, PathBuf};

use typst::{compile, syntax::{RootedPath, VirtualPath, VirtualRoot, VirtualizeError}};
use typst_html::{HtmlDocument, HtmlOptions};
use typst_kit::{
    downloader::SystemDownloader,
    files::{FileStore, FsRoot, SystemFiles},
    fonts::{FontStore, system},
    packages::SystemPackages,
};

use crate::world::SystemWorld;

mod world;
mod rules;

fn main() -> Result<(), VirtualizeError> {
    let project_root = PathBuf::from("./trees");
    let main_path = VirtualPath::virtualize(project_root.as_path(), Path::new("./trees/main.typ"))?;
    let packages = SystemPackages::new(SystemDownloader::new("package-downloader"));
    let system_files = SystemFiles::new(FsRoot::new(project_root), packages);
    let file_store = FileStore::new(system_files);

    let mut font_store = FontStore::new();
    font_store.extend(system()); 

    let main_id = RootedPath::new(VirtualRoot::Project, main_path).intern(); 

    let world = SystemWorld::new(main_id, file_store);
    let doc = compile::<HtmlDocument>(&world).output.unwrap();
    let html = typst_html::html(&doc, &HtmlOptions { pretty: false }).unwrap();
    println!("{}", html);

    Ok(())
}
