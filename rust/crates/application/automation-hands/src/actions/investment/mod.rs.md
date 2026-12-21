# Ownership

This file owns the planned investment family surface in rust/crates/application/automation-hands, specifically valuation request, income and impairment preparation, portfolio reporting and reconciliation bindings. Exact master: rust/crates/application/automation-hands/AUTOMATION-HANDS-DESIGN.md:810, pinned reviewed main f92f21c4bca020860b7ecc05f7cb6133a3fa2a87 plus the composed design preview through Batch143. It owns only the declaration boundary and child interface visibility, without creating new business logic or authority.

Exact direct child companion declarations (5):
- `rust/crates/application/automation-hands/src/actions/investment/request_portfolio_valuation.rs.md` — master line 811; exact planned child request_portfolio_valuation.rs.
- `rust/crates/application/automation-hands/src/actions/investment/prepare_investment_income.rs.md` — master line 812; exact planned child prepare_investment_income.rs.
- `rust/crates/application/automation-hands/src/actions/investment/prepare_impairment_assessment.rs.md` — master line 813; exact planned child prepare_impairment_assessment.rs.
- `rust/crates/application/automation-hands/src/actions/investment/prepare_portfolio_report.rs.md` — master line 814; exact planned child prepare_portfolio_report.rs.
- `rust/crates/application/automation-hands/src/actions/investment/reconcile_investments.rs.md` — master line 815; exact planned child reconcile_investments.rs.

# Does not own

It does not own the implementation of any child, actual execution, private or live data retrieval, access/approval decisions, financial commitments or governing policy. It consumes external owner outcome references and preserves their qualification. Importing or declaring this family must not create any side effect.

# Invariants

Observed market valuation, accounting recognition, cash settlement and posting separate; no portfolio trade or valuation arithmetic in facade.

Every declared child listed in the exact master family has one and only one owning companion, no silent alias modules, and version-independent family documentation must not be confused with runtime support. Unknown or missing child qualification is unresolved, not success.

# Integration

```text
caller-supplied reference descriptor and typed owner outcome metadata
    ↓
src/actions/investment/mod.rs
    ↓
named owner-local child interface and dependent contract reader
```

The family exposes exactly the master-defined children above; their own contracts determine logical fields and outcome classifications. Domain/Runtime/Security/Ledger owners remain independently authoritative.

# Scalability

No semantic limit is imposed on the number of requests or referenced work items handled by the declared interfaces. The facade does not impose cardinality or resource policy; use caller budget and explicit incomplete outcome from the named child without silently omitting members.

# Determinism

Identical descriptor identity, exact child version and caller-supplied context yield stable interface selection. No global mutable registry lookup, ambient time, arbitrary name-based routing or heuristic fallback is introduced by the facade. Unordered interface identities are canonical and missing qualification remains explicit.

# Resource safety

The planned family uses Safe Rust, preserving typed ownership and scoped references. Module declaration must not spawn work, allocate processing resources, write records, make network operations, contact people or initiate financial effects. Child resource budgets and cancellation remain owner-controlled; no fabricated result after interruption.

# Errors

Report missing or unsupported named child interface, incompatible contract version, unresolved contextual evidence and incomplete qualification distinctly. Do not swallow child errors or promote a binding/descriptor status to success, authority or commitment.

# Serialization

Any family-level interface inventory carries stable canonical child name, contract version and exact owning reference, preserving scope/qualification separately. The module declarations define no new financial record or wire protocol; delegate typed values to canonical owners and reject unknown mandatory semantics.

# Testing

Proposed synthetic acceptance: Toy portfolio valuation estimate V1, income draft I1, no accounting recognition/ledger receipt: uncommitted observations.

Assert exact direct-child closure (5 declarations), including the canonical source-to-companion alias where present, with no duplicate or missing names. Confirm family import has no side effects and child evidence status remains independent. Acceptance: NotRun.
