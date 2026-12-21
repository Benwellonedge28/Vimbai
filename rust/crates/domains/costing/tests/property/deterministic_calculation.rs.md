# Ownership

This file owns the planned deterministic calculation verification for Costing `tests/property`. Planned target `tests/property/deterministic_calculation.rs` appears in the [pinned master](../../COSTING-DESIGN.md) at pinned source line 3839.

# Does not own

This file does not own Common Money, the pure Cost Accounting formulas, Inventory movement authority, Accounting recognition, Ledger posting, settlement or Book/tenant grants.

# Invariants

Delegated arithmetic conserves input: assigned plus explicit unassigned (including any rounding residual) equals pool amount per currency. A driver is dimension-qualified and nonnegative for proportional allocation. Cycles cannot run unless the selected calculation contract explicitly supports the method. Carry deterministic calculation as a typed input or output of the declared tests / property contract; do not infer it from a shared label, zero or unrelated owner status.

Stable recipient IDs and typed method revision, not input ordering, determine residual assignment and serialized exact outputs.

# Integration

```text
scoped pool balances and qualified dated driver observations
   ↓
deterministic calculation
   ↓
allocation reconciliation and cost object projections
```

Resolve existing owner evidence without guessing and record typed result/provenance before exposing output.

# Scalability

No semantic limit is imposed on legitimate deterministic calculation inputs. Use admitted bounded work, deterministic continuations for large scopes, and explicit incomplete status when progress stops.

# Determinism

Pin tenant, Book, currency, method and source revisions before execution. Order equal candidates by stable scoped IDs; use an explicit, invariant-preserving tie rule for residuals rather than iteration order.

# Resource safety

Use safe Rust, checked exact arithmetic via owners, operational budgets and redacted evidence. Release write guards before remote lookups; cooperative cancellation must not discard committed effects.

# Errors

`InvalidDriver`, `UndefinedBasis`, `CycleUnsupported`, `ConservationMismatch`, `BudgetExceeded` are typed where applicable. Never convert missing source, ambiguity, unknown commit or a resource ceiling into a verified zero or success.

# Serialization

Version `PoolSnapshotId`, `DriverObservationId`, `RuleRevision`, `Currency`, `InputAmount`, `AssignedAmount`, `ResidualAmount`. Carry exact Money as an accepted lossless format and preserve explicit currency, measurements and nullable status. Distinguish absent, unknown, invalid and measured zero.

# Testing

File-specific proposed acceptance (NotRun): Allocate USD100.01 across three equal weights under stable-ID tie order. Reverse input enumeration across samples and require identical recipient amounts and residual. Change method revision and preserve new provenance.

Original acceptance context: Use [E](../../COSTING-ACCEPTANCE-149.md#e) and the invariant above. Assert the exact source identity and result and verify no unintended business writes; **NotRun** for this planned module.
