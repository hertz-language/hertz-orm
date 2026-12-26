use hertz_orm::{FieldMetadata, FieldType, Model, ModelMetadata};
struct User;
impl Model for User {
    fn metadata() -> ModelMetadata {
        ModelMetadata {
            name: "User".into(),
            storage_name: "users".into(),
            fields: vec![FieldMetadata {
                name: "id".into(),
                field_type: FieldType::Integer,
                nullable: false,
                primary_key: true,
            }],
            relations: vec![],
        }
    }
}
#[test]
fn metadata_exposes_primary_key() {
    let metadata = User::metadata();
    assert_eq!(metadata.storage_name, "users");
    assert!(metadata.fields[0].primary_key);
}
