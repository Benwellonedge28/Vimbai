<!-- Comparison of issued and consumed quantities; planned design only, no implementation claimed. -->

# Ownership

This file owns comparison of issued and consumed quantities.

# Does not own

This file does not own financial posting, physical procedures or unrelated owner effects.

# Invariants

Unused issue quantity not assigned as loss or return automatically.

# Integration

~~~text
Qualified manufacturing evidence for material reconciliation
   ↓
Comparison of issued and consumed quantities
   ↓
Scoped reconciliation reader
~~~

# Scalability

Read the scoped material reconciliation references by stable identity in bounded batches.

# Determinism

Freeze the scoped native IDs and version governing material reconciliation and preserve the original cut.

# Resource safety

Refuse missing scope before adding or exposing material reconciliation evidence.

# Errors

MissingMaterialReconciliationEvidence, ScopeMismatch.

# Serialization

Encode comparison of issued and consumed quantities with distinct owner identity and cut references.

# Testing

**Proposed; NotRun.** Ten issued less eight consumed leaves two unused.
