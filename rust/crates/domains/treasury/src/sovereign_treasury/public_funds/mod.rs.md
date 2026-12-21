# Ownership

This file owns the sovereign treasury / public funds module surface contract for Treasury `sovereign_treasury/public_funds`. The planned target `src/sovereign_treasury/public_funds/mod.rs` appears in the [pinned master](../../../TREASURY-DESIGN.md) at source line 829.

Exact repository placement verified against [pinned master](../../../TREASURY-DESIGN.md) line 829 for `rust/crates/domains/treasury/src/sovereign_treasury/public_funds/mod.rs`. Planned design only, not implementation evidence.

# Does not own

This file does not own bank custody or payment execution, qualified source observations, Accounting recognition, Ledger posting, investment trades or regulatory decisions.

# Invariants

Preserve fiscal period, restricted fund and counterparty identities. A consolidation adjustment never edits source Books. Treasury does not make statutory appropriations or legal determinations; no remit, borrow or move money. Expose declared child interfaces: `consolidated_fund.rs`, `contingency_fund.rs`, `public_fund_availability.rs`, `public_fund_reference.rs`, `restricted_public_fund.rs`, `special_purpose_fund.rs`, `treasury_single_account.rs`. Import is inert and cannot approve or move money.

Reconciliation rule: public fund registry preserves restriction source and fund ID; listing cannot release funds; direct owner interfaces are exactly public_fund_reference.rs, consolidated_fund.rs, treasury_single_account.rs, special_purpose_fund.rs, contingency_fund.rs, restricted_public_fund.rs, public_fund_availability.rs. Merely importing the facade has no effects.

Exact direct planned child contracts: `consolidated_fund.rs.md`, `contingency_fund.rs.md`, `public_fund_availability.rs.md`, `public_fund_reference.rs.md`, `restricted_public_fund.rs.md`, `special_purpose_fund.rs.md`, `treasury_single_account.rs.md`.

# Integration

```text
qualified public mandates, Accounting and corporate scope evidence
   ↓
sovereign treasury / public funds module surface
   ↓
sovereign or consolidated cash evidence
```

Preserve original source identity and scoped operation; provider observation, external settlement, reconciliation, and durable accounting effect are distinct.

# Scalability

No semantic limit is imposed on eligible sovereign treasury / public funds module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `FiscalPeriodUnknown`, `CounterpartyUnverified`, `RestrictedFunds`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `CountryOrEntityId`, `FiscalPeriod`, `Scope`, `SnapshotId`, `Currency`, `RestrictionRef`, `PairRef`, `OwnerReceipt`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Two synthetic fund rows equal in nominal amount; one has a restricted designation and the other no designation; absence remains unknown, not unrestricted.

Case trace: [q](../../../TREASURY-ACCEPTANCE-157.md#q).

Apply [Q](../../../TREASURY-ACCEPTANCE-157.md#q) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
