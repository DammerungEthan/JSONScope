//! Árbol jerárquico de objetos y arrays.

mod model;
mod tree;

pub use crate::core::Segment;
pub use model::{Kind, TreeState, lookup, path_string};
pub use tree::show;
