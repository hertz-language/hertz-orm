//! Explicit relation metadata.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RelationKind {
    OneToOne,
    OneToMany,
    ManyToOne,
    ManyToMany,
    Embedded,
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Relation {
    pub name: String,
    pub target_model: String,
    pub kind: RelationKind,
    pub mapped_by: Option<String>,
}
