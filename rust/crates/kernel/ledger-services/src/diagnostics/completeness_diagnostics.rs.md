<!-- Ledger Services completeness diagnostics; planned design only, no implementation claimed. -->

# Ownership

This file owns the Ledger Services `diagnostics/completeness_diagnostics` contract for authorized operator or support reader. Its source destination, `rust/crates/kernel/ledger-services/src/diagnostics/completeness_diagnostics.rs`, is planned in the pinned crate design and is not implemented at this commit.

# Does not own

This file does not own accounting policy, authority issuance, restore activation, consensus, cryptographic primitive implementation, or canonical ledger effects. Read those from their owning services; this module composes them for its declared result.

# Invariants

Identify safe checked interval counts and reasons for coverage gaps without leaking restricted identities. Diagnostics describe evidence and never execute remediation.

# Integration

~~~text
structured scoped operation observations
   ↓
Ledger Services completeness diagnostics
   ↓
authorized operator or support reader
~~~

# Scalability

No semantic limit is imposed on eligible scoped diagnostics work. Bound report and metrics cardinality without emitting sensitive evidence or changing observed status. Actual limits and partial coverage must be explicit.

# Determinism

Replay at the same snapshot, input editions and policy using stable typed keys and fixed ordering. A resource budget may change the terminal coverage, but never the values or provenance of already qualified rows.

# Resource safety

Bound report and metrics cardinality without emitting sensitive evidence or changing observed status. Implement with Safe Rust; propagate cancellation and release owned permits, cursors and leases on every exit. Do not hold an owner write lock while awaiting external reads.

# Errors

Expose distinguishable outcomes for UnknownCause, RestrictedDetail, NotRun. Map them at the boundary with safe details and include a retry or restart indication only where the scoped original identity remains valid.

# Serialization

Carry the schema version, scoped IDs and actual grade with SafeErrorCode, Observation, Correlation, Coverage, Limitation. Exact numeric values use Common encodings and currency/basis; distinguish zero, absent, withheld and unknown. Unknown versions cannot qualify automatically.

# Testing

**Proposed; NotRun.** LS97-08 acceptance (NotRun). In this module, exercise an observation and an indeterminate case, checking that no remediation or ledger write occurs. Check the stated invariant, typed result or refusal, comparable cut and absence of unintended writes. Named owner fixture LS97-08: Given: A bounded diagnostic reaches a source gap after two completed checks; the third failed to start. Expected: Return explicit incomplete work, keep safe completed observations and no fabricated cause or automatic remediation.

## As built, 2027-01-01

Built in `completeness_diagnostics.rs`. The ledger kernel's own types are reused rather than made again.
