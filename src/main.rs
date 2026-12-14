use std::{
    path::Path,
    sync::LazyLock,
};

use git2::{Repository, StatusOptions};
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

    let repo = Repository::open(".").unwrap();
    let mut status_opt = StatusOptions::new();
    status_opt.pathspec("trees/*").include_unmodified(true);
    let statuses = repo.statuses(Some(&mut status_opt)).unwrap();
    for status in statuses.into_iter() {
       println!("status: {:?} path: {}", status.status(), status.path().unwrap()) 
    }

    compile::compile_all(&mut world, *ROOT);
}
