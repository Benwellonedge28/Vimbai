# Ownership

This file owns the debt management / analysis module surface contract for Treasury `debt_management/analysis`. The planned target `src/debt_management/analysis/mod.rs` appears in the [pinned master](../../../TREASURY-DESIGN.md) at source line 562.

Exact repository placement verified against [pinned master](../../../TREASURY-DESIGN.md) line 562 for `rust/crates/domains/treasury/src/debt_management/analysis/mod.rs`. Planned design only, not implementation evidence.

# Does not own

This file does not own bank custody or payment execution, qualified source observations, Accounting recognition, Ledger posting, investment trades or regulatory decisions.

# Invariants

Keep offered limit, borrowing authority, draw, disbursement and debt service separately evidenced. No payment, order, draw, pledge or settlement execution. Finance costs require existing owner basis; do not assume release of collateral from expected repayment. Expose declared child interfaces: `covenant_monitoring.rs`, `currency_debt_mix.rs`, `debt_concentration.rs`, `debt_maturity_profile.rs`, `fixed_floating_mix.rs`, `weighted_funding_cost.rs`. Import is inert and cannot approve or move money.

Reconciliation rule: analysis interface preserves scenario input and observation origin; equal outputs with different assumptions are not interchangeable; direct owner interfaces are exactly debt_maturity_profile.rs, weighted_funding_cost.rs, fixed_floating_mix.rs, currency_debt_mix.rs, debt_concentration.rs, covenant_monitoring.rs. Merely importing the facade has no effects.

Exact direct planned child contracts: `covenant_monitoring.rs.md`, `currency_debt_mix.rs.md`, `debt_concentration.rs.md`, `debt_maturity_profile.rs.md`, `fixed_floating_mix.rs.md`, `weighted_funding_cost.rs.md`.

# Integration

```text
qualified liabilities, facility and instrument evidence
   ↓
debt management / analysis module surface
   ↓
non-executing debt and funding plan review
```

Preserve original source identity and scoped operation; provider observation, external settlement, reconciliation, and durable accounting effect are distinct.

# Scalability

No semantic limit is imposed on eligible debt management / analysis module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ExposureUnverified`, `TermsStale`, `SettlementMissing`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `FacilityId`, `InstrumentRef`, `AuthorityRef`, `DrawStatus`, `Amount`, `Currency`, `ServiceDate`, `SettlementEvidence`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Projection A and B show same total but distinct input editions; facade returns two labeled analyses, neither an actual repayment receipt.

Case trace: [m](../../../TREASURY-ACCEPTANCE-157.md#m).

Apply [M](../../../TREASURY-ACCEPTANCE-157.md#m) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
