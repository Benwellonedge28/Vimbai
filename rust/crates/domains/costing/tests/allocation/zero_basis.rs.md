# Ownership

This file owns the planned zero basis verification for Costing `tests/allocation`. Planned target `tests/allocation/zero_basis.rs` appears in the [pinned master](../../COSTING-DESIGN.md) at pinned source line 3753.

# Does not own

This file does not own Common Money, the pure Cost Accounting formulas, Inventory movement authority, Accounting recognition, Ledger posting, settlement or Book/tenant grants.

# Invariants

Delegated arithmetic conserves input: assigned plus explicit unassigned (including any rounding residual) equals pool amount per currency. A driver is dimension-qualified and nonnegative for proportional allocation. Cycles cannot run unless the selected calculation contract explicitly supports the method. Zero basis carries numerator and denominator evidence and units whenever a ratio is involved. An absent or zero denominator must not silently produce zero.

Verified zero total basis is undefined and retains the entire pool as unassigned, not equal-split or excluded without an explanation.

# Integration

```text
scoped pool balances and qualified dated driver observations
   ↓
zero basis
   ↓
allocation reconciliation and cost object projections
```

Resolve existing owner evidence without guessing and record typed result/provenance before exposing output.

# Scalability

No semantic limit is imposed on legitimate zero basis inputs. Use admitted bounded work, deterministic continuations for large scopes, and explicit incomplete status when progress stops.

# Determinism

Pin tenant, Book, currency, method and source revisions before execution. Order equal candidates by stable scoped IDs; use an explicit, invariant-preserving tie rule for residuals rather than iteration order.

# Resource safety

Use safe Rust, checked exact arithmetic via owners, operational budgets and redacted evidence. Release write guards before remote lookups; cooperative cancellation must not discard committed effects.

# Errors

`InvalidDriver`, `UndefinedBasis`, `CycleUnsupported`, `ConservationMismatch`, `BudgetExceeded` are typed where applicable. Never convert missing source, ambiguity, unknown commit or a resource ceiling into a verified zero or success.

# Serialization

Version `PoolSnapshotId`, `DriverObservationId`, `RuleRevision`, `Currency`, `InputAmount`, `AssignedAmount`, `ResidualAmount`. Carry exact Money as an accepted lossless format and preserve explicit currency, measurements and nullable status. Distinguish absent, unknown, invalid and measured zero.

# Testing

File-specific proposed acceptance (NotRun): Apply three explicitly observed zero weights to USD100.01 and require UndefinedBasis, no allocation entries, and exact residual USD100.01; missing one weight returns incomplete instead.

Original acceptance context: Use [E](../../COSTING-ACCEPTANCE-149.md#e) and the invariant above. Assert the exact source identity and result and verify no unintended business writes; **NotRun** for this planned module.
