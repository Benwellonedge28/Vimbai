<!-- Ordinary component records bind approved editions; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative lineage of approved civilian item references.

# Does not own

This file does not own techniques, formulations, equipment control or stock mutation.

# Invariants

Bind ordinary assembly record to authorized scoped component ID and revision. Approved successor substitution affects only eligible future planning revisions; keep actual historical issue as separate evidence. Unknown or cross-scope reference or cycle holds successor.

# Integration

~~~text
Approved ordinary item plan and Catalogue entries
   ↓
Ordinary component records bind approved editions
   ↓
Planning and audit readers
~~~

# Scalability

Validate bounded graph coverage.

# Determinism

Pin exact IDs and editions without ingestion order.

# Resource safety

Records only; no procedures or physical action.

# Errors

ComponentUnknown, ComponentScopeMismatch, ReferenceCycle.

# Serialization

Plan and component IDs, approved editions and substitution lineage.

# Testing

**Proposed; NotRun.** Stationery kit with A stays mapped to A in old work; later B only applies to separately approved new planning.
