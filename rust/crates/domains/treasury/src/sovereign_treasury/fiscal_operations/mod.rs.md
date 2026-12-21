# Ownership

This file owns the sovereign treasury / fiscal operations module surface contract for Treasury `sovereign_treasury/fiscal_operations`. The planned target `src/sovereign_treasury/fiscal_operations/mod.rs` appears in the [pinned master](../../../TREASURY-DESIGN.md) at source line 839.

Exact repository placement verified against [pinned master](../../../TREASURY-DESIGN.md) line 839 for `rust/crates/domains/treasury/src/sovereign_treasury/fiscal_operations/mod.rs`. Planned design only, not implementation evidence.

# Does not own

This file does not own bank custody or payment execution, qualified source observations, Accounting recognition, Ledger posting, investment trades or regulatory decisions.

# Invariants

Preserve fiscal period, restricted fund and counterparty identities. A consolidation adjustment never edits source Books. Treasury does not make statutory appropriations or legal determinations; no remit, borrow or move money. Expose declared child interfaces: `appropriation_reference.rs`, `financing_requirement.rs`, `fiscal_balance.rs`, `fiscal_position.rs`, `fiscal_position_history.rs`, `primary_balance.rs`, `public_expenditure_inputs.rs`, `public_revenue_inputs.rs`. Import is inert and cannot approve or move money.

Reconciliation rule: fiscal operation records carry fiscal period and edition explicitly, retaining provisional intent separately from sourced observation; direct owner interfaces are exactly fiscal_position.rs, public_revenue_inputs.rs, public_expenditure_inputs.rs, fiscal_balance.rs, primary_balance.rs, financing_requirement.rs, appropriation_reference.rs, fiscal_position_history.rs. Merely importing the facade has no effects.

Exact direct planned child contracts: `appropriation_reference.rs.md`, `financing_requirement.rs.md`, `fiscal_balance.rs.md`, `fiscal_position.rs.md`, `fiscal_position_history.rs.md`, `primary_balance.rs.md`, `public_expenditure_inputs.rs.md`, `public_revenue_inputs.rs.md`.

# Integration

```text
qualified public mandates, Accounting and corporate scope evidence
   ↓
sovereign treasury / fiscal operations module surface
   ↓
sovereign or consolidated cash evidence
```

Preserve original source identity and scoped operation; provider observation, external settlement, reconciliation, and durable accounting effect are distinct.

# Scalability

No semantic limit is imposed on eligible sovereign treasury / fiscal operations module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `FiscalPeriodUnknown`, `CounterpartyUnverified`, `RestrictedFunds`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `CountryOrEntityId`, `FiscalPeriod`, `Scope`, `SnapshotId`, `Currency`, `RestrictionRef`, `PairRef`, `OwnerReceipt`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Two fiscal records label the same programme in different fiscal periods; facade returns two separate revisions, neither constitutes funding execution.

Case trace: [q](../../../TREASURY-ACCEPTANCE-157.md#q).

Apply [Q](../../../TREASURY-ACCEPTANCE-157.md#q) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
