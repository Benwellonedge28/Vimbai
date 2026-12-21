<!-- Historical Reproducibility evidence boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns the planned historical reproducibility verification for Costing `tests/property`. Planned target `tests/property/historical_reproducibility.rs` appears in the [pinned master](../../COSTING-DESIGN.md) at source line 3842. The pinned owner design declares `tests/property/historical_reproducibility.rs` at line 3842.

# Does not own

This file does not own Common Money, the pure Cost Accounting formulas, Inventory movement authority, Accounting recognition, Ledger posting, settlement or Book/tenant grants.

# Invariants

Delegated arithmetic conserves input: assigned plus explicit unassigned (including any rounding residual) equals pool amount per currency. A driver is dimension-qualified and nonnegative for proportional allocation. Cycles cannot run unless the selected calculation contract explicitly supports the method. Carry historical reproducibility as a typed input or output of the declared tests / property contract; do not infer it from a shared label, zero or unrelated owner status.

# Integration

~~~text
scoped pool balances and qualified dated driver observations
   ↓
Historical Reproducibility evidence boundary
   ↓
allocation reconciliation and cost object projections
~~~

# Scalability

No semantic limit is imposed on legitimate historical reproducibility inputs. Use admitted bounded work, deterministic continuations for large scopes, and explicit incomplete status when progress stops.

# Determinism

Pin tenant, Book, currency, method and source revisions before execution. Order equal candidates by stable scoped IDs; use an explicit, invariant-preserving tie rule for residuals rather than iteration order.

# Resource safety

Use safe Rust, checked exact arithmetic via owners, operational budgets and redacted evidence. Release write guards before remote lookups; cooperative cancellation must not discard committed effects.

# Errors

`InvalidDriver`, `UndefinedBasis`, `CycleUnsupported`, `ConservationMismatch`, `BudgetExceeded` are typed where applicable. Never convert missing source, ambiguity, unknown commit or a resource ceiling into a verified zero or success.

# Serialization

Version `PoolSnapshotId`, `DriverObservationId`, `RuleRevision`, `Currency`, `InputAmount`, `AssignedAmount`, `ResidualAmount`. Carry exact Money as an accepted lossless format and preserve explicit currency, measurements and nullable status. Distinguish absent, unknown, invalid and measured zero.

# Testing

**Proposed; NotRun.** **NotRun.** USD 100.01 with three equal weights at 2dp assigns 33.34, 33.34, 33.33 in stable recipient-ID order. A zero-total basis records UndefinedBasis and all USD 100.01 unassigned; a retry cannot allocate twice. At the historical reproducibility boundary, make the original observation incomplete while retaining the prior qualified record. Verify the declared invariant explicitly: Carry historical reproducibility as a typed input or output of the declared tests / property contract; do not infer it from a shared label, zero or unrelated owner status. Compare the independent source result, not an inferred write.
