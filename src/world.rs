use std::sync::LazyLock;

use typst::{
    Features, Library, LibraryExt, World,
    diag::FileResult,
    foundations::{Bytes, Datetime, Duration, NativeRuleMap},
    syntax::{FileId, RootedPath, Source, VirtualPath, VirtualRoot},
    text::{Font, FontBook},
    utils::LazyHash,
};
use typst_kit::{
    datetime::Time,
    files::{FileStore, SystemFiles},
    fonts::{self, FontStore},
};

use crate::rules;

static EMPTY_ID: LazyLock<FileId> = LazyLock::new(|| {
    FileId::unique(RootedPath::new(
        VirtualRoot::Project,
        VirtualPath::new("<empty>").unwrap(),
    ))
});

pub struct SystemWorld {
    main: FileId,
    files: FileStore<SystemFiles>,
    library: LazyHash<Library>,
    fonts: FontStore,
    now: Time,
}

impl SystemWorld {
    pub fn set_main(&mut self, main: FileId) {
        self.main = main;
    }

    pub fn new(files: FileStore<SystemFiles>) -> Self {
        let mut rules = NativeRuleMap::new();
        rules::register(&mut rules);

        let mut fonts = FontStore::new();
        fonts.extend(fonts::system());

        let mut library = Library::builder().with_features(Features::all()).build();
        library.rules = rules;

        Self {
            main: *EMPTY_ID,
            files,
            library: LazyHash::new(library),
            fonts,
            now: Time::system(),
        }
    }
}

impl World for SystemWorld {
    fn library(&self) -> &LazyHash<Library> {
        &self.library
    }

    fn book(&self) -> &LazyHash<FontBook> {
        self.fonts.book()
    }

    fn main(&self) -> FileId {
        self.main
    }

    fn source(&self, id: FileId) -> FileResult<Source> {
        self.files.source(id)
    }

    fn file(&self, id: FileId) -> FileResult<Bytes> {
        self.files.file(id)
    }

    fn font(&self, index: usize) -> Option<Font> {
        self.fonts.font(index)
    }

    fn today(&self, offset: Option<Duration>) -> Option<Datetime> {
        self.now.today(offset)
    }
}
