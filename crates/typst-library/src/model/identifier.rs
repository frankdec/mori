use std::path::PathBuf;

use ecow::EcoString;
use typst_macros::elem;
use typst_utils::PicoStr;

use crate::foundations::{Content, Smart, Str};


#[elem]
pub struct IdenElem {
    #[required]
    pub identifier: Str,
    pub body: Content,
}

