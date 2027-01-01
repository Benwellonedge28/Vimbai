<!-- Compensation Reference; planned design only, no implementation claimed. -->

# Ownership

This file owns the Ledger Services `distributed_verification/cross_ledger/compensation_reference` contract for authorized distributed ledger reviewer. The pinned owner design declares `src/distributed_verification/cross_ledger/compensation_reference.rs` at line 1054.

# Does not own

This file does not own accounting policy, authority issuance, restore activation, consensus, cryptographic primitive implementation, or canonical ledger effects. Read those from their owning services; this module composes them for its declared result.

# Invariants

Bind a separately authorized compensating action and its independent receipt, never rewrite prior commit histories. Compare compatible owner positions and retain incomplete per-side outcomes.

# Integration

~~~text
partition and participant evidence from independent owner ports
   ↓
Compensation Reference
   ↓
authorized distributed ledger reviewer
~~~

# Scalability

No semantic limit is imposed on eligible scoped distributed verification work. Use bounded parallel reads and carry explicit missing participants without inferring a final distributed outcome. Actual limits and partial coverage must be explicit.

# Determinism

Replay at the same snapshot, input editions and policy using stable typed keys and fixed ordering. A resource budget may change the terminal coverage, but never the values or provenance of already qualified rows.

# Resource safety

Use bounded parallel reads and carry explicit missing participants without inferring a final distributed outcome. Implement with Safe Rust; propagate cancellation and release owned permits, cursors and leases on every exit. Do not hold an owner write lock while awaiting external reads.

# Errors

Expose distinguishable outcomes for IncomparableEpoch, CoverageGap, PartialOutcome. Map them at the boundary with safe details and include a retry or restart indication only where the scoped original identity remains valid.

# Serialization

Carry the schema version, scoped IDs and actual grade with AuthorityEpoch, PartitionId, ContiguousCut, ParticipantOutcome, Scope. Exact numeric values use Common encodings and currency/basis; distinguish zero, absent, withheld and unknown. Unknown versions cannot qualify automatically.

# Testing

**Proposed; NotRun.** Given: Replicas both report position 800 from different epochs. One cross-Book participant's authoritative commit exists while another is unavailable. Expected: Offsets are incomparable; grouped outcome is partial-known with the other side Unknown, not global commit or abort. In this module, vary epoch or remove one participant outcome while preserving equal reported offsets. Check the stated invariant, typed result or refusal, comparable cut and absence of unintended writes.

## As built, 2027-01-01

Built in `compensation_reference.rs`. The ledger kernel's own types are reused rather than made again.
