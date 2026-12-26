//! ORM/ODM metadata; no persistence adapter is bundled.
pub mod field;
pub mod model;
pub mod relation;
pub use field::{FieldMetadata, FieldType};
pub use model::{Model, ModelMetadata};
pub use relation::{Relation, RelationKind};
