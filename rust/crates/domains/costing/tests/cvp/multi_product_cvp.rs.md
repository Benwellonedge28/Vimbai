# Ownership

This file owns the planned multi product cvp verification for Costing `tests/cvp`. Planned target `tests/cvp/multi_product_cvp.rs` appears in the [pinned master](../../COSTING-DESIGN.md) at pinned source line 3782.

# Does not own

This file does not own Common Money, the pure Cost Accounting formulas, Inventory movement authority, Accounting recognition, Ledger posting, settlement or Book/tenant grants.

# Invariants

No-feasible solution, undefined ratio, exact zero and missing evidence are distinct. Require comparable cost, mix, price and capacity assumptions. Never post a projected margin or present it as a verified realized result. Carry multi product cvp as a typed input or output of the declared tests / cvp contract; do not infer it from a shared label, zero or unrelated owner status.

Mixture-weighted break-even requires explicit compatible units and scope for each product's contribution; missing member coverage cannot be treated as zero.

# Integration

```text
approved exact costs and scenario inputs
   ↓
multi product cvp
   ↓
decision review
```

Resolve existing owner evidence without guessing and record typed result/provenance before exposing output.

# Scalability

No semantic limit is imposed on legitimate multi product cvp inputs. Use admitted bounded work, deterministic continuations for large scopes, and explicit incomplete status when progress stops.

# Determinism

Pin tenant, Book, currency, method and source revisions before execution. Order equal candidates by stable scoped IDs; use an explicit, invariant-preserving tie rule for residuals rather than iteration order.

# Resource safety

Use safe Rust, checked exact arithmetic via owners, operational budgets and redacted evidence. Release write guards before remote lookups; cooperative cancellation must not discard committed effects.

# Errors

`UndefinedContribution`, `Infeasible`, `UnqualifiedScenario`, `BudgetExceeded` are typed where applicable. Never convert missing source, ambiguity, unknown commit or a resource ceiling into a verified zero or success.

# Serialization

Version `ScenarioId`, `AssumptionsRevision`, `CostBasis`, `Currency`, `SalesMix`, `Feasibility`, `Metrics`. Carry exact Money as an accepted lossless format and preserve explicit currency, measurements and nullable status. Distinguish absent, unknown, invalid and measured zero.

# Testing

File-specific proposed acceptance (NotRun): For a bundle of 3 A items at USD4 contribution and 1 B at USD8, contribution per bundle USD20, fixed USD100 implies 5 bundles. Exclude B's observation and require unresolved mix.

Original acceptance context: Use [L](../../COSTING-ACCEPTANCE-149.md#l) and the invariant above. Assert the exact source identity and result and verify no unintended business writes; **NotRun** for this planned module.
