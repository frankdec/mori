use std::{
    path::{Path, PathBuf},
    sync::{Arc, LazyLock},
};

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

pub fn compile_once(path: impl AsRef<Path>) {
    let world = SystemWorld::new(path, &FILES).unwrap();
    let doc = typst::compile::<HtmlDocument>(&world).output.unwrap();
    let html = typst_html::html(&doc, &HtmlOptions { pretty: true }).unwrap();
    println!("{html}");
}
