# Ownership

This file owns the basis apportionment / bases module surface contract for Costing `basis_apportionment/bases`. Planned target `src/basis_apportionment/bases/mod.rs` appears in the [pinned master](../../../COSTING-DESIGN.md) at source line 910.

Exact planned location: [pinned master](../../../COSTING-DESIGN.md) line 910; design only, not implementation or execution evidence.

# Does not own

This file does not own Common Money, the pure Cost Accounting formulas, Inventory movement authority, Accounting recognition, Ledger posting, settlement or Book/tenant grants.

# Invariants

Delegated arithmetic conserves input: assigned plus explicit unassigned (including any rounding residual) equals pool amount per currency. A driver is dimension-qualified and nonnegative for proportional allocation. Cycles cannot run unless the selected calculation contract explicitly supports the method. Declare only these mapped child interfaces: `asset_value_basis.rs`, `consumption_basis.rs`, `custom_basis.rs`, `floor_area_basis.rs`, `headcount_basis.rs`, `replacement_value_basis.rs`, `requisition_basis.rs`, `volume_basis.rs`. Registration does not execute work.

Reconciliation rule: Basis descriptors retain exact source driver type and observed quantity status, without choosing an allocation method implicitly. Exact direct child contracts: `asset_value_basis.rs`, `consumption_basis.rs`, `custom_basis.rs`, `floor_area_basis.rs`, `headcount_basis.rs`, `replacement_value_basis.rs`, `requisition_basis.rs`, `volume_basis.rs`. This is a future child design only; the existing flat module remains the sole active implementation until independently reviewed atomic compatibility migration.

# Integration

```text
scoped pool balances and qualified dated driver observations
   ↓
basis apportionment / bases module surface
   ↓
allocation reconciliation and cost object projections
```

Resolve existing owner evidence without guessing and record typed result/provenance before exposing output.

# Scalability

No semantic limit is imposed on legitimate basis apportionment / bases module surface inputs. Use admitted bounded work, deterministic continuations for large scopes, and explicit incomplete status when progress stops.

# Determinism

Pin tenant, Book, currency, method and source revisions before execution. Order equal candidates by stable scoped IDs; use an explicit, invariant-preserving tie rule for residuals rather than iteration order.

# Resource safety

Use safe Rust, checked exact arithmetic via owners, operational budgets and redacted evidence. Release write guards before remote lookups; cooperative cancellation must not discard committed effects.

# Errors

`InvalidDriver`, `UndefinedBasis`, `CycleUnsupported`, `ConservationMismatch`, `BudgetExceeded` are typed where applicable. Never convert missing source, ambiguity, unknown commit or a resource ceiling into a verified zero or success.

# Serialization

Version `PoolSnapshotId`, `DriverObservationId`, `RuleRevision`, `Currency`, `InputAmount`, `AssignedAmount`, `ResidualAmount`. Carry exact Money as an accepted lossless format and preserve explicit currency, measurements and nullable status. Distinguish absent, unknown, invalid and measured zero.

# Testing

File-specific proposed acceptance (NotRun): Basis B1 uses hours and B2 uses units, both numeric 5; retain distinct dimensions and source identity.

Use [E](../../../COSTING-ACCEPTANCE-149.md#e) and the invariant above. Assert the exact source identity and result and verify no unintended business writes; **NotRun** for this planned module.
