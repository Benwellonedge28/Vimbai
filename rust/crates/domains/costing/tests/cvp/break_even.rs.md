# Ownership

This file owns the planned break even verification for Costing `tests/cvp`. Planned target `tests/cvp/break_even.rs` appears in the [pinned master](../../COSTING-DESIGN.md) at pinned source line 3778.

# Does not own

This file does not own Common Money, the pure Cost Accounting formulas, Inventory movement authority, Accounting recognition, Ledger posting, settlement or Book/tenant grants.

# Invariants

No-feasible solution, undefined ratio, exact zero and missing evidence are distinct. Require comparable cost, mix, price and capacity assumptions. Never post a projected margin or present it as a verified realized result. Break even carries evidence for the comparison basis, exact amount/currency and sign convention. An undefined ratio is distinct from a verified zero.

Qualified break-even uses a positive scoped unit contribution on the same pricing and period basis; this is an estimate only, not sales or inventory approval.

# Integration

```text
approved exact costs and scenario inputs
   ↓
break even
   ↓
decision review
```

Resolve existing owner evidence without guessing and record typed result/provenance before exposing output.

# Scalability

No semantic limit is imposed on legitimate break even inputs. Use admitted bounded work, deterministic continuations for large scopes, and explicit incomplete status when progress stops.

# Determinism

Pin tenant, Book, currency, method and source revisions before execution. Order equal candidates by stable scoped IDs; use an explicit, invariant-preserving tie rule for residuals rather than iteration order.

# Resource safety

Use safe Rust, checked exact arithmetic via owners, operational budgets and redacted evidence. Release write guards before remote lookups; cooperative cancellation must not discard committed effects.

# Errors

`UndefinedContribution`, `Infeasible`, `UnqualifiedScenario`, `BudgetExceeded` are typed where applicable. Never convert missing source, ambiguity, unknown commit or a resource ceiling into a verified zero or success.

# Serialization

Version `ScenarioId`, `AssumptionsRevision`, `CostBasis`, `Currency`, `SalesMix`, `Feasibility`, `Metrics`. Carry exact Money as an accepted lossless format and preserve explicit currency, measurements and nullable status. Distinguish absent, unknown, invalid and measured zero.

# Testing

File-specific proposed acceptance (NotRun): At approved fixed USD80 and positive unit contribution USD10, expect 8 units. Change the currency on one input and return incompatible basis with no qualified unit answer.

Original acceptance context: Use [L](../../COSTING-ACCEPTANCE-149.md#l) and the invariant above. Assert the exact source identity and result and verify no unintended business writes; **NotRun** for this planned module.
