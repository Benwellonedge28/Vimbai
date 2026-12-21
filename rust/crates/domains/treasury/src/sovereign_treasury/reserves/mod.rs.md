# Ownership

This file owns the sovereign treasury / reserves module surface contract for Treasury `sovereign_treasury/reserves`. The planned target `src/sovereign_treasury/reserves/mod.rs` appears in the [pinned master](../../../TREASURY-DESIGN.md) at source line 863.

Exact repository placement verified against [pinned master](../../../TREASURY-DESIGN.md) line 863 for `rust/crates/domains/treasury/src/sovereign_treasury/reserves/mod.rs`. Planned design only, not implementation evidence.

# Does not own

This file does not own bank custody or payment execution, qualified source observations, Accounting recognition, Ledger posting, investment trades or regulatory decisions.

# Invariants

Preserve fiscal period, restricted fund and counterparty identities. A consolidation adjustment never edits source Books. Treasury does not make statutory appropriations or legal determinations; no remit, borrow or move money. Expose declared child interfaces: `foreign_currency_reserves.rs`, `reserve_adequacy_inputs.rs`, `reserve_liquidity.rs`, `reserve_monitoring.rs`, `sovereign_reserve_reference.rs`. Import is inert and cannot approve or move money.

Reconciliation rule: reserve position catalogue reports exact dated observations separate from prospective scenarios; direct owner interfaces are exactly sovereign_reserve_reference.rs, foreign_currency_reserves.rs, reserve_adequacy_inputs.rs, reserve_liquidity.rs, reserve_monitoring.rs. Merely importing the facade has no effects.

Exact direct planned child contracts: `foreign_currency_reserves.rs.md`, `reserve_adequacy_inputs.rs.md`, `reserve_liquidity.rs.md`, `reserve_monitoring.rs.md`, `sovereign_reserve_reference.rs.md`.

# Integration

```text
qualified public mandates, Accounting and corporate scope evidence
   ↓
sovereign treasury / reserves module surface
   ↓
sovereign or consolidated cash evidence
```

Preserve original source identity and scoped operation; provider observation, external settlement, reconciliation, and durable accounting effect are distinct.

# Scalability

No semantic limit is imposed on eligible sovereign treasury / reserves module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `FiscalPeriodUnknown`, `CounterpartyUnverified`, `RestrictedFunds`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `CountryOrEntityId`, `FiscalPeriod`, `Scope`, `SnapshotId`, `Currency`, `RestrictionRef`, `PairRef`, `OwnerReceipt`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): One reserve observation dated D1 and a projection at D2 report same value; facade labels one historical and one hypothetical without merging.

Case trace: [q](../../../TREASURY-ACCEPTANCE-157.md#q).

Apply [Q](../../../TREASURY-ACCEPTANCE-157.md#q) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
