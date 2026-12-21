# Ownership

This file owns the group treasury module surface contract for Treasury `group_treasury`. The planned target `src/group_treasury/mod.rs` appears in the [pinned master](../../TREASURY-DESIGN.md) at pinned source line 929.

# Does not own

This file does not own bank custody or payment execution, qualified source observations, Accounting recognition, Ledger posting, investment trades or regulatory decisions.

# Invariants

Preserve fiscal period, restricted fund and counterparty identities. A consolidation adjustment never edits source Books. Treasury does not make statutory appropriations or legal determinations; no remit, borrow or move money. Expose declared child interfaces: `centralized_treasury.rs`, `decentralized_treasury.rs`, `group_cash_visibility.rs`, `group_currency_exposure.rs`, `group_entity_reference.rs`, `group_liquidity.rs`, `group_reconciliation.rs`, `intercompany_funding.rs`, `intercompany_netting.rs`, `treasury_group.rs`. Import is inert and cannot approve or move money.

Group position preserves member scopes and restricts derived totals to eligible evidence.

# Integration

```text
qualified public mandates, Accounting and corporate scope evidence
   ↓
group treasury module surface
   ↓
sovereign or consolidated cash evidence
```

Preserve original source identity and scoped operation; provider observation, external settlement, reconciliation, and durable accounting effect are distinct.

# Scalability

No semantic limit is imposed on eligible group treasury module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `FiscalPeriodUnknown`, `CounterpartyUnverified`, `RestrictedFunds`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `CountryOrEntityId`, `FiscalPeriod`, `Scope`, `SnapshotId`, `Currency`, `RestrictionRef`, `PairRef`, `OwnerReceipt`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Group A available USD100 and member B EUR100 restricted; display eligible groups without converting by label or authorizing group transfer. Compare equal values across F1 and F2 with distinct qualified member references; no overwrite on a new cut.

Original acceptance context: Apply [Q](../../TREASURY-ACCEPTANCE-157.md#q) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
