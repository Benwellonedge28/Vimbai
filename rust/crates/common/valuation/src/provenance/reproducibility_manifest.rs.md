<!-- Valuation measurement replay manifest; planned design only, no implementation claimed. -->

# Ownership

This file owns binding one measurement to immutable observed editions and calculation references.

# Does not own

This file does not own market source corrections or creating a replacement ledger event.

# Invariants

Replay uses only frozen editions available at the saved cutoff; revaluation uses a new linked identity and must not mutate prior evidence.

# Integration

~~~text
Qualified measurement and pinned market observations
   ↓
Valuation measurement replay manifest
   ↓
Historical replay and revaluation review
~~~

# Scalability

Page frozen observation references with no semantic count cap.

# Determinism

Keep effective and received cutoffs distinct; order references by scoped identity and edition.

# Resource safety

Check scoped access on resolved references; fail without disclosing inaccessible keys.

# Errors

EvidenceUnavailable and ReplayMismatch do not replace the existing measurement.

# Serialization

Serialize measurement identity, both cutoffs, evidence references and method edition.

# Testing

**Proposed; NotRun.** After a correction arrives past the cutoff, reproduce the old value and verify a separately requested revaluation carries a new linked identity.
