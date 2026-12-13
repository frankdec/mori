use std::{
    path::Path,
    sync::LazyLock,
};

use typst_kit::{
    downloader::SystemDownloader,
    files::{FileStore, FsRoot, SystemFiles},
    packages::SystemPackages,
};

use crate::world::SystemWorld;

mod rules;
mod world;
mod compile;

static ROOT: LazyLock<&Path> = LazyLock::new(|| Path::new("./trees/"));
    
fn main() {
    let files = {
        let pkg = SystemPackages::new(SystemDownloader::new("pkg"));
        let sys_files = SystemFiles::new(FsRoot::new(ROOT.to_path_buf()), pkg);
        FileStore::new(sys_files)
    };
    let mut world = SystemWorld::new(files);
    compile::compile_all(&mut world, *ROOT);
}
