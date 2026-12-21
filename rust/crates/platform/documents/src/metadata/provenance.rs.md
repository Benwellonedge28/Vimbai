<!-- Exact metadata provenance; planned design only, no implementation claimed. -->

# Ownership

This file owns binding one field assertion to owner and source edition.

# Does not own

This file does not own upgrading authority or approving release.

# Invariants

Legacy references cannot qualify changed current metadata; provenance retains the strength of the original claim.

# Integration

~~~text
Owner source evidence
   ↓
Exact metadata provenance
   ↓
Audit and verification
~~~

# Scalability

Traverse lineage under scoped budgets.

# Determinism

Pin source editions and stable edges.

# Resource safety

Disclose only necessary permitted source labels.

# Errors

SourceUnknown differs from ReferenceMismatch.

# Serialization

Store producer, source and typed claim refs.

# Testing

**Proposed; NotRun.** Predecessor proof remains historical and cannot qualify changed current fields.
