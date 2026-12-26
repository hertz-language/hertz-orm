//! Model metadata contract.
use crate::{FieldMetadata, Relation};
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ModelMetadata {
    pub name: String,
    pub storage_name: String,
    pub fields: Vec<FieldMetadata>,
    pub relations: Vec<Relation>,
}
pub trait Model {
    fn metadata() -> ModelMetadata;
}
