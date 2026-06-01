//! The domain-agnostic engine: glob matching, directive types, the parser, the [`Target`] trait,
//! and the decoupled severity [`Ladder`]. Always available; knows nothing about any domain.

mod directive;
pub mod glob;
mod ladder;
mod parse;
mod target;

pub use directive::{Action, Directive};
pub use glob::Pattern;
pub use ladder::Ladder;
pub use parse::{parse, parse_as, ParseError};
pub use target::Target;
