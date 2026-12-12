use std::{fs::read_to_string, path::PathBuf};

use typst::{Library, World, diag::{FileError, FileResult}, foundations::{Bytes, Datetime, Duration}, syntax::{FileId, Source, VirtualRoot}, text::{Font, FontBook}, utils::LazyHash};

struct SystemWorld {
    root: PathBuf,
    main: PathBuf,
    library: LazyHash<Library>,
    font_book: LazyHash<FontBook>,
}

impl SystemWorld {
    fn file_path(&self, id: FileId) -> FileResult<PathBuf> {
        id.get().vpath().realize(self.root.as_path())
            .map_err(FileError::Realize)
    }

    fn read_to_string(&self, id: FileId) -> FileResult<String> {
        self.file_path(id)
            .and_then(|file_path| {
                read_to_string(file_path.as_path())
                    .map_err(|error| FileError::from_io(error, file_path.as_path()))
            })
    }
}

impl World for SystemWorld {
    fn library(&self) ->  &LazyHash<Library>  {
        &self.library
    }

    fn book(&self) ->  &LazyHash<FontBook>  {
        &self.font_book
    }

    fn main(&self) -> FileId {
        todo!()
    }

    fn source(&self, id: FileId) -> FileResult<Source>  {
        self.read_to_string(id).map(|text| Source::new(id, text))
    }

    fn file(&self, id: FileId) -> FileResult<Bytes>  {
        self.read_to_string(id).map(Bytes::from_string)
    }

    fn font(&self, index: usize) -> Option<Font>  {
        None
    }

    fn today(&self, offset: Option<Duration>) -> Option<Datetime>  {
        None
    }
} 
