use std::{path::Path, sync::LazyLock};

use typst::{
    Features, Library, LibraryExt, World, diag::FileResult, foundations::{Bytes, Datetime, Dict, Duration, NativeRuleMap, Value::Str}, syntax::{FileId, RootedPath, Source, VirtualPath, VirtualRoot, VirtualizeError}, text::{Font, FontBook}, utils::LazyHash,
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

pub type WorldCreationResult = Result<SystemWorld, VirtualizeError>;

impl SystemWorld {
    pub fn new(main: impl AsRef<Path>, files: FileStore<SystemFiles>) -> WorldCreationResult {
        let mut rules = NativeRuleMap::new();
        rules::register(&mut rules);

        let mut fonts = FontStore::new();
        fonts.extend(fonts::system());

        let main_stem = main.as_ref().file_stem().unwrap().to_string_lossy();
        let main_vpath = VirtualPath::virtualize(Path::new("./trees/"), main.as_ref())?;
        let main_id = RootedPath::new(VirtualRoot::Project, main_vpath).intern();

        let mut inputs = Dict::new();
        inputs.insert("stem".into(), Str(main_stem.into()));

        let mut library = Library::builder()
            .with_inputs(inputs)
            .with_features(Features::all())
            .build();
        library.rules = rules;

        Ok(Self {
            main: main_id,
            files,
            library: LazyHash::new(library),
            fonts,
            now: Time::system(),
        })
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
