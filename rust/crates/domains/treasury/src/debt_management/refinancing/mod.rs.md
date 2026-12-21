# Ownership

This file owns the debt management / refinancing module surface contract for Treasury `debt_management/refinancing`. The planned target `src/debt_management/refinancing/mod.rs` appears in the [pinned master](../../../TREASURY-DESIGN.md) at source line 553.

Exact repository placement verified against [pinned master](../../../TREASURY-DESIGN.md) line 553 for `rust/crates/domains/treasury/src/debt_management/refinancing/mod.rs`. Planned design only, not implementation evidence.

# Does not own

This file does not own bank custody or payment execution, qualified source observations, Accounting recognition, Ledger posting, investment trades or regulatory decisions.

# Invariants

Keep offered limit, borrowing authority, draw, disbursement and debt service separately evidenced. No payment, order, draw, pledge or settlement execution. Finance costs require existing owner basis; do not assume release of collateral from expected repayment. Expose declared child interfaces: `early_repayment_proposal.rs`, `maturity_extension_proposal.rs`, `refinancing_comparison.rs`, `refinancing_opportunity.rs`, `refinancing_requirement.rs`, `restructuring_reference.rs`. Import is inert and cannot approve or move money.

Reconciliation rule: refinancing interface exposes proposed terms and sourced terms separately; a proposal alone cannot replace an obligation; direct owner interfaces are exactly refinancing_requirement.rs, refinancing_opportunity.rs, refinancing_comparison.rs, early_repayment_proposal.rs, maturity_extension_proposal.rs, restructuring_reference.rs. Merely importing the facade has no effects.

Exact direct planned child contracts: `early_repayment_proposal.rs.md`, `maturity_extension_proposal.rs.md`, `refinancing_comparison.rs.md`, `refinancing_opportunity.rs.md`, `refinancing_requirement.rs.md`, `restructuring_reference.rs.md`.

# Integration

```text
qualified liabilities, facility and instrument evidence
   ↓
debt management / refinancing module surface
   ↓
non-executing debt and funding plan review
```

Preserve original source identity and scoped operation; provider observation, external settlement, reconciliation, and durable accounting effect are distinct.

# Scalability

No semantic limit is imposed on eligible debt management / refinancing module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ExposureUnverified`, `TermsStale`, `SettlementMissing`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `FacilityId`, `InstrumentRef`, `AuthorityRef`, `DrawStatus`, `Amount`, `Currency`, `ServiceDate`, `SettlementEvidence`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Proposals P1 and P2 have same nominal rate but different original debt IDs; neither changes the existing debt reference or marks it settled.

Case trace: [m](../../../TREASURY-ACCEPTANCE-157.md#m).

Apply [M](../../../TREASURY-ACCEPTANCE-157.md#m) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
