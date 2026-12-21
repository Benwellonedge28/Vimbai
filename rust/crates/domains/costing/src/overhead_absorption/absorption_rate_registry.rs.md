<!-- Costing absorption rate registry contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the absorption rate registry contract for Costing `overhead_absorption`. Planned target `src/overhead_absorption/absorption_rate_registry.rs` appears in the pinned master at source line 942.

# Does not own

This file does not own Common Money, the pure Cost Accounting formulas, Inventory movement authority, Accounting recognition, Ledger posting, settlement or Book/tenant grants; no external dispatch, physical control, or financial effect.

# Invariants

Keep denominator unit, actual and practical capacity, rate revision and exact amount together. Zero capacity is not a zero rate; a true zero numerator over positive capacity can produce zero. Fixed overhead treatment depends on the selected method and never mutates source costs. Absorption rate registry carries numerator and denominator evidence and units whenever a ratio is involved. An absent or zero denominator must not silently produce zero.

# Integration

~~~text
cost pool and capacity/currency evidence
   ↓
Costing absorption rate registry contract
   ↓
qualified costing snapshots
~~~

# Scalability

No semantic limit is imposed on legitimate absorption rate registry inputs. Use admitted bounded work, deterministic continuations for large scopes, and explicit incomplete status when progress stops.

# Determinism

Pin tenant, Book, currency, method and source revisions before execution. Order equal candidates by stable scoped IDs; use an explicit, invariant-preserving tie rule for residuals rather than iteration order.

# Resource safety

Use safe Rust, checked exact arithmetic via owners, operational budgets and redacted evidence. Release write guards before remote lookups; cooperative cancellation must not discard committed effects.

# Errors

`UndefinedRate`, `IncompatibleUnit`, `UnqualifiedCapacity`, `BudgetExceeded` are typed where applicable. Never convert missing source, ambiguity, unknown commit or a resource ceiling into a verified zero or success.

# Serialization

Version `PoolId`, `CapacityObservation`, `CapacityUnit`, `MethodRevision`, `ExactRate`, `AbsorbedAmount`, `Variance`. Carry exact Money as an accepted lossless format and preserve explicit currency, measurements and nullable status. Distinguish absent, unknown, invalid and measured zero.

# Testing

**Proposed; NotRun.** USD 84,000 over 28,000 machine-hours gives USD 3 per machine-hour and fully absorbs USD 84,000 at observed capacity; at zero hours the rate is undefined. Separate negative fixture: keep the other pinned inputs and the numeric value equal, but substitute the evidence record for absorption rate registry from another Book or owner revision. The current absorption rate registry evidence must not qualify, even with equal values; neither record is rewritten.
