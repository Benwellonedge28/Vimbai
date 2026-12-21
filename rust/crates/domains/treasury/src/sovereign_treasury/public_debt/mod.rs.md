# Ownership

This file owns the sovereign treasury / public debt module surface contract for Treasury `sovereign_treasury/public_debt`. The planned target `src/sovereign_treasury/public_debt/mod.rs` appears in the [pinned master](../../../TREASURY-DESIGN.md) at source line 850.

Exact repository placement verified against [pinned master](../../../TREASURY-DESIGN.md) line 850 for `rust/crates/domains/treasury/src/sovereign_treasury/public_debt/mod.rs`. Planned design only, not implementation evidence.

# Does not own

This file does not own bank custody or payment execution, qualified source observations, Accounting recognition, Ledger posting, investment trades or regulatory decisions.

# Invariants

Preserve fiscal period, restricted fund and counterparty identities. A consolidation adjustment never edits source Books. Treasury does not make statutory appropriations or legal determinations; no remit, borrow or move money. Expose declared child interfaces: `debt_sustainability_inputs.rs`, `domestic_debt_reference.rs`, `external_debt_reference.rs`, `multilateral_loan_reference.rs`, `public_debt_portfolio.rs`, `public_debt_service.rs`, `sovereign_bond_reference.rs`, `sovereign_guarantee_reference.rs`, `sovereign_refinancing_plan.rs`, `treasury_bill_reference.rs`. Import is inert and cannot approve or move money.

Reconciliation rule: public debt records preserve original instrument ID, currency and edition independent of narrative status; direct owner interfaces are exactly public_debt_portfolio.rs, domestic_debt_reference.rs, external_debt_reference.rs, sovereign_bond_reference.rs, treasury_bill_reference.rs, multilateral_loan_reference.rs, sovereign_guarantee_reference.rs, public_debt_service.rs, debt_sustainability_inputs.rs, sovereign_refinancing_plan.rs. Merely importing the facade has no effects.

Exact direct planned child contracts: `debt_sustainability_inputs.rs.md`, `domestic_debt_reference.rs.md`, `external_debt_reference.rs.md`, `multilateral_loan_reference.rs.md`, `public_debt_portfolio.rs.md`, `public_debt_service.rs.md`, `sovereign_bond_reference.rs.md`, `sovereign_guarantee_reference.rs.md`, `sovereign_refinancing_plan.rs.md`, `treasury_bill_reference.rs.md`.

# Integration

```text
qualified public mandates, Accounting and corporate scope evidence
   ↓
sovereign treasury / public debt module surface
   ↓
sovereign or consolidated cash evidence
```

Preserve original source identity and scoped operation; provider observation, external settlement, reconciliation, and durable accounting effect are distinct.

# Scalability

No semantic limit is imposed on eligible sovereign treasury / public debt module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `FiscalPeriodUnknown`, `CounterpartyUnverified`, `RestrictedFunds`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `CountryOrEntityId`, `FiscalPeriod`, `Scope`, `SnapshotId`, `Currency`, `RestrictionRef`, `PairRef`, `OwnerReceipt`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Two synthetic public obligations share an issue nickname, differ by instrument and currency; reader keeps separate records rather than conflating debt.

Case trace: [q](../../../TREASURY-ACCEPTANCE-157.md#q).

Apply [Q](../../../TREASURY-ACCEPTANCE-157.md#q) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
