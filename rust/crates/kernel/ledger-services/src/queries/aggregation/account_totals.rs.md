<!-- Account Totals; planned design only, no implementation claimed. -->

# Ownership

This file owns the Ledger Services `queries/aggregation/account_totals` contract for authorized ledger query consumer. The pinned owner design declares `src/queries/aggregation/account_totals.rs` at line 867.

# Does not own

This file does not own chart policy, domain accounting treatment, authorization decisions, exact numeric primitives, canonical ledger effects, or database isolation. Read those from their owning services; this module composes them for its declared result.

# Invariants

Keep opening, period movement and closing separate per account and prove comparable dimensions before adding. Qualify only the selection actually covered; an acknowledgement is not proof of complete source coverage.

# Integration

~~~text
pinned query selection and owner-issued snapshot
   ↓
Account Totals
   ↓
authorized ledger query consumer
~~~

# Scalability

No semantic limit is imposed on eligible scoped queries work. Apply bounded batches and backpressure; no silent truncation and no cursor advancement ahead of completion. Actual limits and partial coverage must be explicit.

# Determinism

Replay at the same snapshot, input editions and policy using stable typed keys and fixed ordering. A resource budget may change the terminal coverage, but never the values or provenance of already qualified rows.

# Resource safety

Apply bounded batches and backpressure; no silent truncation and no cursor advancement ahead of completion. Implement with Safe Rust; propagate cancellation and release owned permits, cursors and leases on every exit. Do not hold an owner write lock while awaiting external reads.

# Errors

Expose distinguishable outcomes for ScopeChanged, SnapshotExpired, IncompleteCoverage. Map them at the boundary with safe details and include a retry or restart indication only where the scoped original identity remains valid.

# Serialization

Carry the schema version, scoped IDs and actual grade with QueryIdentity, RecordedCut, StableOrderKey, Coverage, ReadGrade. Exact numeric values use Common encodings and currency/basis; distinguish zero, absent, withheld and unknown. Unknown versions cannot qualify automatically.

# Testing

**Proposed; NotRun.** Given: Three rows share a timestamp and the second is the page boundary. The original snapshot expires before page two; another generation happens to use the same numeric boundary. Expected: Continue without gaps or duplicates on a valid original cut; reject reuse across generations. Expiry requires restart and cannot silently join page sets. In this module, read the same selection in one pass and resumed after a failure, including equal timestamp rows and a changed snapshot. Check the stated invariant, typed result or refusal, comparable cut and absence of unintended writes.

## As built, 2027-01-01

Built in `account_totals.rs`. The ledger kernel's own types are reused rather than made again.
