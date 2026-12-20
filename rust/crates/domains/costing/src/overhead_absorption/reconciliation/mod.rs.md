<!-- Src Overhead Absorption Reconciliation composition contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the declared module boundary and its named canonical children: `absorption_variance.rs`, `idle_capacity_cost.rs`, `over_absorption.rs`, `overhead_reconciliation.rs`, `under_absorption.rs`. The pinned owner design declares `src/overhead_absorption/reconciliation/mod.rs` at line 957.

# Does not own

This file does not own Common Money, the pure Cost Accounting formulas, Inventory movement authority, Accounting recognition, Ledger posting, settlement or Book/tenant grants.

# Invariants

Keep denominator unit, actual and practical capacity, rate revision and exact amount together. Zero capacity is not a zero rate; a true zero numerator over positive capacity can produce zero. Fixed overhead treatment depends on the selected method and never mutates source costs. Declare only these mapped child interfaces: `absorption_variance.rs`, `idle_capacity_cost.rs`, `over_absorption.rs`, `overhead_reconciliation.rs`, `under_absorption.rs`. Registration does not execute work. Preserve child authority for `absorption_variance.rs`, `idle_capacity_cost.rs`, `over_absorption.rs`, `overhead_reconciliation.rs`, `under_absorption.rs`; declaring these interfaces does not accept a record or create an owner effect.

# Integration

~~~text
cost pool and capacity/currency evidence
   ↓
Src Overhead Absorption Reconciliation composition contract
   ↓
qualified costing snapshots
~~~

# Scalability

No semantic limit is imposed on legitimate overhead absorption / reconciliation module surface inputs. Use admitted bounded work, deterministic continuations for large scopes, and explicit incomplete status when progress stops.

# Determinism

Pin tenant, Book, currency, method and source revisions before execution. Order equal candidates by stable scoped IDs; use an explicit, invariant-preserving tie rule for residuals rather than iteration order.

# Resource safety

Use safe Rust, checked exact arithmetic via owners, operational budgets and redacted evidence. Release write guards before remote lookups; cooperative cancellation must not discard committed effects.

# Errors

`UndefinedRate`, `IncompatibleUnit`, `UnqualifiedCapacity`, `BudgetExceeded` are typed where applicable. Never convert missing source, ambiguity, unknown commit or a resource ceiling into a verified zero or success.

# Serialization

Version `PoolId`, `CapacityObservation`, `CapacityUnit`, `MethodRevision`, `ExactRate`, `AbsorbedAmount`, `Variance`. Carry exact Money as an accepted lossless format and preserve explicit currency, measurements and nullable status. Distinguish absent, unknown, invalid and measured zero.

# Testing

**Proposed; NotRun.** **NotRun.** USD 84,000 over 28,000 machine-hours gives USD 3 per machine-hour and fully absorbs USD 84,000 at observed capacity; at zero hours the rate is undefined. Independently exercise the boundary with `absorption_variance.rs`, `idle_capacity_cost.rs`, `over_absorption.rs`, `overhead_reconciliation.rs`, `under_absorption.rs`. Remove a prerequisite from the synthetic manifest: report incomplete data without substituting a different child result or creating a source effect.
