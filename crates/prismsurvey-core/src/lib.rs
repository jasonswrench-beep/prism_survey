//! Prism Survey's core: the scale record, its `.pscale` file, the response scale settings of the three formats, and the
//! house instructions that follow a scale's format and point count.

pub mod catalogue;
pub mod cover_letter;
pub mod demographics;
pub mod directory;
pub mod formats;
pub mod formula;
pub mod instructions;
pub mod measures;
pub mod model;
pub mod pscale;
pub mod recommend;
pub mod scale;
pub mod search;
pub mod selfcheck;
pub mod study;
pub mod tags;
pub mod text;
pub mod variant;

pub use model::*;
