//! What Filament needs to know about a model at runtime.
//!
//! Filament addresses relationships and columns by name (`relationship("author", "name")`).
//! Laravel Rust's `#[model]` resolves relationships by type, so each model that Filament works
//! with describes its relationships here by name. This is written by hand for now; a derive
//! will generate it from the model's relationship fields.

/// How two tables are related.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RelationshipKind {
    BelongsTo,
    HasMany,
}

/// A relationship of a model, by name.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Relationship {
    pub name: &'static str,
    pub kind: RelationshipKind,
    /// The table of the related model.
    pub related_table: &'static str,
    /// For `BelongsTo`, the column on this model; for `HasMany`, the column on the related model.
    pub foreign_key: &'static str,
    /// The column the foreign key points at.
    pub owner_key: &'static str,
}

impl Relationship {
    pub const fn belongs_to(name: &'static str, related_table: &'static str, foreign_key: &'static str) -> Self {
        Self { name, kind: RelationshipKind::BelongsTo, related_table, foreign_key, owner_key: "id" }
    }

    pub const fn has_many(name: &'static str, related_table: &'static str, foreign_key: &'static str) -> Self {
        Self { name, kind: RelationshipKind::HasMany, related_table, foreign_key, owner_key: "id" }
    }
}

/// A model Filament can build forms and tables for.
pub trait Record {
    const TABLE: &'static str;
    const RELATIONSHIPS: &'static [Relationship];

    /// The relationship called `name`, if the model has one.
    fn relationship(name: &str) -> Option<&'static Relationship> {
        Self::RELATIONSHIPS.iter().find(|relationship| relationship.name == name)
    }
}
