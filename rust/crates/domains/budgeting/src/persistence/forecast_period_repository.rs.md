<!-- Budgeting forecast period repository contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the forecast period repository contract for Budgeting `persistence`. The planned target `src/persistence/forecast_period_repository.rs` appears in the pinned master at source line 2605.

# Does not own

This file does not own statutory mandates, Accounting recognition, Ledger posting, Treasury settlement, source records, grants or reusable mathematical formulas; no external dispatch, physical control, or financial effect.

# Invariants

Atomic amount change and idempotent outcome are required. Provisional offline requests do not spend usable authority; sync ACK is not commit. Resolve unknown outcome by original ID before retry, and use scoped revisions/consistent snapshots. Pin forecast period repository with source edition, authorized scope and explicit time basis. Historical data does not reinterpret itself after an approval or policy change.

# Integration

~~~text
original scoped operation and qualified owner receipts
   ↓
Budgeting forecast period repository contract
   ↓
durable control records and projections
~~~

# Scalability

No semantic limit is imposed on eligible forecast period repository work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `OutcomeUnknown`, `RevisionConflict`, `AuthorityRevoked`, `BudgetExceeded`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `OperationId`, `Scope`, `ExpectedRevision`, `OwnerSequence`, `Fence`, `Watermark`, `CommitReceipt`, `Outcome`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** Two concurrent USD 60 reservations against USD 100 cannot both succeed. Commit one then lose its reply; resolving the original ID returns one receipt and does not apply again. Separate synthetic fixture: For forecast period repository, compare a qualified closed snapshot to the same amounts from a later edition containing pending evidence. The earlier edition cannot acquire later evidence or label it an actual.
