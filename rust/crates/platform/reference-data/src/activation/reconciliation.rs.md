<!-- Dataset activation checks actual alias ownership; planned design only, no implementation claimed. -->

# Ownership

This file owns precommit old/new directed reference reconciliation.

# Does not own

This file does not own publishing active pointer or approving legal alias.

# Invariants

Same counts do not prove same scoped alias target. Require explicit accepted mapping where lineage changes; keep existing active pointer on unresolved or incomplete candidate inventory.

# Integration

~~~text
Old/new manifests and mappings
   ↓
Dataset activation checks actual alias ownership
   ↓
Activation gate
~~~

# Scalability

Compare sorted key/edge streams with bounded diagnostics.

# Determinism

Pin source/target editions and mapping revision.

# Resource safety

Suppress unauthorized reference detail; read only.

# Errors

AliasTargetMismatch, MissingMapping, StaleBaseline.

# Serialization

Alias identity, scoped prior/successor target and mapping evidence.

# Testing

**Proposed; NotRun.** Swap one alias's owner within equal-count release: activation stays blocked.
