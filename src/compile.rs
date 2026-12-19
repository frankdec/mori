use std::{
    fs::read_dir,
    path::{Path, PathBuf},
    sync::{Arc, LazyLock},
};

use typst::diag::{HintedStrResult, SourceResult, Warned};
use typst_html::{HtmlDocument, HtmlOptions};
use typst_kit::{
    downloader::SystemDownloader,
    files::{FileStore, FsRoot, SystemFiles},
    packages::SystemPackages,
};

use crate::world::SystemWorld;

static FILES: LazyLock<Arc<FileStore<SystemFiles>>> = LazyLock::new(|| {
    Arc::new({
        let pkg = SystemPackages::new(SystemDownloader::new("pkg"));
        let sys_files = SystemFiles::new(FsRoot::new(PathBuf::from("./trees/")), pkg);
        FileStore::new(sys_files)
    })
});

pub fn compile_all(root: impl AsRef<Path>) {
    let srcs = read_dir(root).unwrap();
    for src in srcs {
        let entry = src.unwrap();
        let _ = compile_once(entry.path());
    }
}

pub fn compile_once(path: impl AsRef<Path>) -> HintedStrResult<()> {
    let world = SystemWorld::new(path, &FILES).unwrap();

    let Warned {output, warnings} = typst::compile::<HtmlDocument>(&world); 
    match output {
        Ok(doc) => {
            match typst_html::html(&doc, &HtmlOptions { pretty: true }) {
                Ok(html) => {
                    println!("{html}");
                    println!("{:?}", warnings)
                }
                Err(error) => {
                    eprintln!("{:?}", error);
                    println!("{:?}", warnings)
                }
            }
        }
        Err(error) => {
            eprintln!("{:?}", error);
            println!("{:?}", warnings);
        },
    }
    Ok(())
}
