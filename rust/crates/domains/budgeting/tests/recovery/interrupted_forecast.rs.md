<!-- Interrupted Forecast evidence boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns the interrupted forecast verification fixture for Budgeting `tests/recovery`. The pinned owner design declares `tests/recovery/interrupted_forecast.rs` at line 3467.

# Does not own

This file does not own statutory mandates, Accounting recognition, Ledger posting, Treasury settlement, source records, grants or reusable mathematical formulas.

# Invariants

Atomic amount change and idempotent outcome are required. Provisional offline requests do not spend usable authority; sync ACK is not commit. Resolve unknown outcome by original ID before retry, and use scoped revisions/consistent snapshots. Use an isolated scoped fixture for interrupted forecast. Assert exact input and output status, receipt owner and whether the configured backend qualified; absence of evidence is never a pass.

# Integration

~~~text
original scoped operation and qualified owner receipts
   ↓
Interrupted Forecast evidence boundary
   ↓
durable control records and projections
~~~

# Scalability

No semantic limit is imposed on eligible interrupted forecast work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `OutcomeUnknown`, `RevisionConflict`, `AuthorityRevoked`, `BudgetExceeded`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `OperationId`, `Scope`, `ExpectedRevision`, `OwnerSequence`, `Fence`, `Watermark`, `CommitReceipt`, `Outcome`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** **NotRun.** Two concurrent USD 60 reservations against USD 100 cannot both succeed. Commit one then lose its reply; resolving the original ID returns one receipt and does not apply again. At the interrupted forecast boundary, make the original observation incomplete while retaining the prior qualified record. Verify the declared invariant explicitly: Assert exact input and output status, receipt owner and whether the configured backend qualified; absence of evidence is never a pass. Compare the independent source result, not an inferred write.
