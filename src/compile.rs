use std::{fs::read_dir, path::Path};

use typst::{compile, syntax::{RootedPath, VirtualPath, VirtualRoot}};
use typst_html::HtmlOptions;

use crate::world::SystemWorld;

pub fn compile_all(world: &mut SystemWorld, root: impl AsRef<Path>) -> anyhow::Result<()> {
    let dir = read_dir(root).unwrap();
    for entry in dir {
        let entry = entry.unwrap();
        if let Some(extension) = entry.path().extension() {
            if extension == "typ" {
                let vpath = VirtualPath::new(entry.file_name().to_string_lossy()).unwrap();
                let main_id = RootedPath::new(VirtualRoot::Project, vpath).intern();
                world.set_main(main_id);
                let doc = compile::<typst_html::HtmlDocument>(world).output.unwrap();
                let html = typst_html::html(&doc, &HtmlOptions { pretty: false }).unwrap();
                println!("{}", html);
            }
        } else {
            continue;
        }
    }
    Ok(())
}
