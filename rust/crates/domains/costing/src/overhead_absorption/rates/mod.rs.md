# Ownership

This file owns the overhead absorption / rates module surface contract for Costing `overhead_absorption/rates`. Planned target `src/overhead_absorption/rates/mod.rs` appears in the [pinned master](../../../COSTING-DESIGN.md) at source line 948.

Exact planned location: [pinned master](../../../COSTING-DESIGN.md) line 948; design only, not implementation or execution evidence.

# Does not own

This file does not own Common Money, the pure Cost Accounting formulas, Inventory movement authority, Accounting recognition, Ledger posting, settlement or Book/tenant grants.

# Invariants

Keep denominator unit, actual and practical capacity, rate revision and exact amount together. Zero capacity is not a zero rate; a true zero numerator over positive capacity can produce zero. Fixed overhead treatment depends on the selected method and never mutates source costs. Declare only these mapped child interfaces: `custom_rate.rs`, `labour_cost_rate.rs`, `labour_hours_rate.rs`, `machine_hours_rate.rs`, `material_cost_rate.rs`, `production_unit_rate.rs`. Registration does not execute work.

Reconciliation rule: Supplied rate descriptors preserve period, basis dimension, currency and calculation evidence without recasting old rates. Exact direct child contracts: `custom_rate.rs`, `labour_cost_rate.rs`, `labour_hours_rate.rs`, `machine_hours_rate.rs`, `material_cost_rate.rs`, `production_unit_rate.rs`. This is a future child design only; the existing flat module remains the sole active implementation until independently reviewed atomic compatibility migration.

# Integration

```text
cost pool and capacity/currency evidence
   ↓
overhead absorption / rates module surface
   ↓
qualified costing snapshots
```

Resolve existing owner evidence without guessing and record typed result/provenance before exposing output.

# Scalability

No semantic limit is imposed on legitimate overhead absorption / rates module surface inputs. Use admitted bounded work, deterministic continuations for large scopes, and explicit incomplete status when progress stops.

# Determinism

Pin tenant, Book, currency, method and source revisions before execution. Order equal candidates by stable scoped IDs; use an explicit, invariant-preserving tie rule for residuals rather than iteration order.

# Resource safety

Use safe Rust, checked exact arithmetic via owners, operational budgets and redacted evidence. Release write guards before remote lookups; cooperative cancellation must not discard committed effects.

# Errors

`UndefinedRate`, `IncompatibleUnit`, `UnqualifiedCapacity`, `BudgetExceeded` are typed where applicable. Never convert missing source, ambiguity, unknown commit or a resource ceiling into a verified zero or success.

# Serialization

Version `PoolId`, `CapacityObservation`, `CapacityUnit`, `MethodRevision`, `ExactRate`, `AbsorbedAmount`, `Variance`. Carry exact Money as an accepted lossless format and preserve explicit currency, measurements and nullable status. Distinguish absent, unknown, invalid and measured zero.

# Testing

File-specific proposed acceptance (NotRun): Rate R1 is USD/hour period P1, R2 USD/unit P2; reject direct comparison as unlike basis, keep both.

Use [F](../../../COSTING-ACCEPTANCE-149.md#f) and the invariant above. Assert the exact source identity and result and verify no unintended business writes; **NotRun** for this planned module.
