<!-- Costing custom process policy contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the custom process policy contract for Costing `process_costing/methods`. Planned target `src/process_costing/methods/custom_process_policy.rs` appears in the pinned master at source line 1134.

# Does not own

This file does not own Common Money, the pure Cost Accounting formulas, Inventory movement authority, Accounting recognition, Ledger posting, settlement or Book/tenant grants; no external dispatch, physical control, or financial effect.

# Invariants

Reconcile physical movement before applying equivalent-unit methods. Preserve beginning WIP, transfers, completed units, normal and abnormal losses and closing WIP distinctly. Inventory owns movement and Accounting owns recognition. Custom process policy is scoped and versioned; approval and activation are explicit, and replacement must preserve past reads.

# Integration

~~~text
production quantities, movement and completion evidence
   ↓
Costing custom process policy contract
   ↓
production costing and inventory valuation candidates
~~~

# Scalability

No semantic limit is imposed on legitimate custom process policy inputs. Use admitted bounded work, deterministic continuations for large scopes, and explicit incomplete status when progress stops.

# Determinism

Pin tenant, Book, currency, method and source revisions before execution. Order equal candidates by stable scoped IDs; use an explicit, invariant-preserving tie rule for residuals rather than iteration order.

# Resource safety

Use safe Rust, checked exact arithmetic via owners, operational budgets and redacted evidence. Release write guards before remote lookups; cooperative cancellation must not discard committed effects.

# Errors

`PhysicalFlowMismatch`, `CompletionMissing`, `SplitBasisMissing`, `BudgetExceeded` are typed where applicable. Never convert missing source, ambiguity, unknown commit or a resource ceiling into a verified zero or success.

# Serialization

Version `ProcessRunId`, `StageId`, `PhysicalUnits`, `CompletionBasis`, `MethodRevision`, `InputCost`, `ResidualCost`. Carry exact Money as an accepted lossless format and preserve explicit currency, measurements and nullable status. Distinguish absent, unknown, invalid and measured zero.

# Testing

**Proposed; NotRun.** 10 inputs with 7 completed, 2 closing WIP at 50%, 1 independently recorded loss reconcile to 10 physical units; the 2 WIP contribute 1 equivalent unit on the supplied basis, without stock write. Separate negative fixture: keep the other pinned inputs and the numeric value equal, but substitute the evidence record for custom process policy from another Book or owner revision. The current custom process policy evidence must not qualify, even with equal values; neither record is rewritten.
