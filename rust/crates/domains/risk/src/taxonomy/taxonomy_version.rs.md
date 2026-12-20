<!-- Freeze risk taxonomy edition; planned design only, no implementation claimed. -->

# Ownership

This file owns scoped category edition and predecessor links.

# Does not own

This file does not own risk decisions or Book administration.

# Invariants

Taxonomy changes affect only selected Book and preserve recorded historical editions

# Integration

~~~text
Qualified taxonomy editor
   ↓
Freeze risk taxonomy edition
   ↓
Risk register readers
~~~

# Scalability

Use scoped edition indices and bounded category pages.

# Determinism

Freeze edition digest and retain stable category IDs.

# Resource safety

Exclude categories of unauthorized Books when comparing editions.

# Errors

TaxonomyEditionMismatch leaves previous edition active.

# Serialization

BookId, TaxonomyRevision and predecessor digest.

# Testing

**Proposed; NotRun.** Books with different approved categories cannot use each other’s threshold bindings; the earlier edition remains queryable.
