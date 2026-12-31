//! Árbol jerárquico de objetos y arrays.

mod model;
mod tree;

pub use model::{Kind, Segment, TreeState, lookup, path_string};
pub use tree::show;
