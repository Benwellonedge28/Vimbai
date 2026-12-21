<!-- Costing incremental capacity cost contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the incremental capacity cost contract for Costing `incremental_costing`. Planned target `src/incremental_costing/incremental_capacity_cost.rs` appears in the pinned master at source line 1778.

# Does not own

This file does not own Common Money, the pure Cost Accounting formulas, Inventory movement authority, Accounting recognition, Ledger posting, settlement or Book/tenant grants; no external dispatch, physical control, or financial effect.

# Invariants

Keep measured constraints and hypothetical changes separate. Opportunity costs and capital charges are advisory unless existing policy owners recognize an independent business event. Incremental capacity cost carries numerator and denominator evidence and units whenever a ratio is involved. An absent or zero denominator must not silently produce zero.

# Integration

~~~text
scenario assumptions and capacity evidence
   ↓
Costing incremental capacity cost contract
   ↓
management decision review
~~~

# Scalability

No semantic limit is imposed on legitimate incremental capacity cost inputs. Use admitted bounded work, deterministic continuations for large scopes, and explicit incomplete status when progress stops.

# Determinism

Pin tenant, Book, currency, method and source revisions before execution. Order equal candidates by stable scoped IDs; use an explicit, invariant-preserving tie rule for residuals rather than iteration order.

# Resource safety

Use safe Rust, checked exact arithmetic via owners, operational budgets and redacted evidence. Release write guards before remote lookups; cooperative cancellation must not discard committed effects.

# Errors

`ScenarioMissing`, `Infeasible`, `UnsupportedConstraint`, `BudgetExceeded` are typed where applicable. Never convert missing source, ambiguity, unknown commit or a resource ceiling into a verified zero or success.

# Serialization

Version `ScenarioId`, `AssumptionsRevision`, `ConstraintId`, `CapacityUnit`, `FeasibleStatus`, `EvidenceRef`. Carry exact Money as an accepted lossless format and preserve explicit currency, measurements and nullable status. Distinguish absent, unknown, invalid and measured zero.

# Testing

**Proposed; NotRun.** A forecast requests 12 units at 1 machine-hour each when qualified capacity is 10 hours. Return the binding 10-hour constraint and unresolved 2-unit gap rather than silently truncating. Separate synthetic fixture: Compare an explicit exact zero incremental capacity cost from the pinned fixture with absent evidence for the same field. Preserve zero without coercing the absent field into a comparable numeric result.
