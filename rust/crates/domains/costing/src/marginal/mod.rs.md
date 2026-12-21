# Ownership

This file owns the marginal module surface contract for Costing `marginal`. Planned target `src/marginal/mod.rs` appears in the [pinned master](../../COSTING-DESIGN.md) at source line 1000.

Exact planned placement: [pinned master](../../COSTING-DESIGN.md) at source line 1000; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own Common Money, the pure Cost Accounting formulas, Inventory movement authority, Accounting recognition, Ledger posting, settlement or Book/tenant grants.

# Invariants

Keep denominator unit, actual and practical capacity, rate revision and exact amount together. Zero capacity is not a zero rate; a true zero numerator over positive capacity can produce zero. Fixed overhead treatment depends on the selected method and never mutates source costs. Declare only these mapped child interfaces: `absorption_marginal_reconciliation.rs`, `contribution_analysis.rs`, `contribution_record.rs`, `marginal_cost_snapshot.rs`, `marginal_costing_policy.rs`, `marginal_costing_request.rs`, `marginal_costing_result.rs`, `marginal_income_dataset.rs`, `variable_cost_profile.rs`. Registration does not execute work.

Reconciliation rule: An abstract marginal snapshot cites capacity unit and method edition independently of the fixed-cost treatment in its source capture; missing denominator and explicitly zero denominator do not imply zero rate. Exact direct child contracts: `absorption_marginal_reconciliation.rs`, `contribution_analysis.rs`, `contribution_record.rs`, `marginal_cost_snapshot.rs`, `marginal_costing_policy.rs`, `marginal_costing_request.rs`, `marginal_costing_result.rs`, `marginal_income_dataset.rs`, `variable_cost_profile.rs`. Direct child contracts: `absorption_marginal_reconciliation.rs`, `contribution_analysis.rs`, `contribution_record.rs`, `marginal_cost_snapshot.rs`, `marginal_costing_policy.rs`, `marginal_costing_request.rs`, `marginal_costing_result.rs`, `marginal_income_dataset.rs`, `variable_cost_profile.rs`.

# Integration

```text
cost pool and capacity/currency evidence
   ↓
marginal module surface
   ↓
qualified costing snapshots
```

Resolve existing owner evidence without guessing and record typed result/provenance before exposing output.

# Scalability

No semantic limit is imposed on legitimate marginal module surface inputs. Use admitted bounded work, deterministic continuations for large scopes, and explicit incomplete status when progress stops.

# Determinism

Pin tenant, Book, currency, method and source revisions before execution. Order equal candidates by stable scoped IDs; use an explicit, invariant-preserving tie rule for residuals rather than iteration order.

# Resource safety

Use safe Rust, checked exact arithmetic via owners, operational budgets and redacted evidence. Release write guards before remote lookups; cooperative cancellation must not discard committed effects.

# Errors

`UndefinedRate`, `IncompatibleUnit`, `UnqualifiedCapacity`, `BudgetExceeded` are typed where applicable. Never convert missing source, ambiguity, unknown commit or a resource ceiling into a verified zero or success.

# Serialization

Version `PoolId`, `CapacityObservation`, `CapacityUnit`, `MethodRevision`, `ExactRate`, `AbsorbedAmount`, `Variance`. Carry exact Money as an accepted lossless format and preserve explicit currency, measurements and nullable status. Distinguish absent, unknown, invalid and measured zero.

# Testing

File-specific proposed acceptance (NotRun): Read synthetic capacity descriptors 0 hours and absent hours alongside an exact recorded amount; assert undefined for zero hours, unavailable for absent hours, and original cost record stays unchanged.

Use [F](../../COSTING-ACCEPTANCE-149.md#f) and the invariant above. Assert the exact source identity and result and verify no unintended business writes; **NotRun** for this planned module.
