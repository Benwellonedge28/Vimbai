<!-- Budgeting optimisation budget contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the optimisation budget contract for Budgeting `resources`. The planned target `src/resources/optimisation_budget.rs` appears in the pinned master at source line 2777.

# Does not own

This file does not own statutory mandates, Accounting recognition, Ledger posting, Treasury settlement, source records, grants or reusable mathematical formulas; no external dispatch, physical control, or financial effect.

# Invariants

Atomic amount change and idempotent outcome are required. Provisional offline requests do not spend usable authority; sync ACK is not commit. Resolve unknown outcome by original ID before retry, and use scoped revisions/consistent snapshots. Keep optimisation budget attached to the named resources record and its scoped validity; distinguish missing, requested, accepted and independently verified.

# Integration

~~~text
original scoped operation and qualified owner receipts
   ↓
Budgeting optimisation budget contract
   ↓
durable control records and projections
~~~

# Scalability

No semantic limit is imposed on eligible optimisation budget work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `OutcomeUnknown`, `RevisionConflict`, `AuthorityRevoked`, `BudgetExceeded`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `OperationId`, `Scope`, `ExpectedRevision`, `OwnerSequence`, `Fence`, `Watermark`, `CommitReceipt`, `Outcome`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** Two concurrent USD 60 reservations against USD 100 cannot both succeed. Commit one then lose its reply; resolving the original ID returns one receipt and does not apply again. Separate negative fixture: keep the other pinned inputs and the numeric value equal, but substitute the evidence record for optimisation budget from another Book or owner revision. The current optimisation budget evidence must not qualify, even with equal values; neither record is rewritten.
