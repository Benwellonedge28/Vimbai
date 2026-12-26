> **Do not create this Rust file.** `posted` in `revision.rs` does this. Reason and full list: [the folder page](../mod.rs.md). The rest of this page is kept as
> design history.

<!-- Finalized gross evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns freeze qualified run arithmetic and immutable inputs at close.

# Does not own

This file does not own sending payment or ledger commitment.

# Invariants

USD240 from accepted 24×USD10 remains finalized when later approved hours become 26; USD20 is separate correction draft.

# Integration

~~~text
Approved payroll calculation revision and closing evidence
   ↓
Finalized gross evidence
   ↓
Payroll history reader
~~~

# Scalability

Freeze aggregates and stream supporting rows by cut.

# Determinism

Pin every exact source rate and quantity.

# Resource safety

Guard state transition against stale or unapproved scope.

# Errors

FinalisationEvidenceMissing and RevisionConflict.

# Serialization

Persist approved snapshots, finalization and correction refs separately.

# Testing

**Proposed; NotRun.** Verify original gross remains USD240 after late correction.
