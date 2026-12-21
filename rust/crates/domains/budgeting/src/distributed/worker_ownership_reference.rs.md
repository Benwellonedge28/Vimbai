<!-- Budgeting worker ownership reference contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the worker ownership reference contract for Budgeting `distributed`. The planned target `src/distributed/worker_ownership_reference.rs` appears in the pinned master at source line 2744.

# Does not own

This file does not own statutory mandates, Accounting recognition, Ledger posting, Treasury settlement, source records, grants or reusable mathematical formulas; no external dispatch, physical control, or financial effect.

# Invariants

Atomic amount change and idempotent outcome are required. Provisional offline requests do not spend usable authority; sync ACK is not commit. Resolve unknown outcome by original ID before retry, and use scoped revisions/consistent snapshots. Worker ownership reference carries exact source, scope, revision and responsible owner evidence. An observation cannot become a verified fact by presence alone.

# Integration

~~~text
original scoped operation and qualified owner receipts
   ↓
Budgeting worker ownership reference contract
   ↓
durable control records and projections
~~~

# Scalability

No semantic limit is imposed on eligible worker ownership reference work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `OutcomeUnknown`, `RevisionConflict`, `AuthorityRevoked`, `BudgetExceeded`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `OperationId`, `Scope`, `ExpectedRevision`, `OwnerSequence`, `Fence`, `Watermark`, `CommitReceipt`, `Outcome`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** Two concurrent USD 60 reservations against USD 100 cannot both succeed. Commit one then lose its reply; resolving the original ID returns one receipt and does not apply again. Separate synthetic fixture: Reuse the display label of worker ownership reference on a different exact identifier in a second owner namespace. The qualified first identifier stays distinct and the second cannot inherit its classification, relationship or authority.


## Placement boundary clarification (NotRun)

The distributed work catalogue records an opaque responsible-worker reference plus work partition edition. It does not grant access, schedule workers or execute a mutation.

File-specific proposed fixture (NotRun): Two synthetic work descriptors share a worker label but have different work partition identities and historical editions. Retain both without scheduling or changing owner state.
