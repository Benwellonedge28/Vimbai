# Ownership

This file owns the sovereign treasury / intergovernmental module surface contract for Treasury `sovereign_treasury/intergovernmental`. The planned target `src/sovereign_treasury/intergovernmental/mod.rs` appears in the [pinned master](../../../TREASURY-DESIGN.md) at source line 871.

Exact repository placement verified against [pinned master](../../../TREASURY-DESIGN.md) line 871 for `rust/crates/domains/treasury/src/sovereign_treasury/intergovernmental/mod.rs`. Planned design only, not implementation evidence.

# Does not own

This file does not own bank custody or payment execution, qualified source observations, Accounting recognition, Ledger posting, investment trades or regulatory decisions.

# Invariants

Preserve fiscal period, restricted fund and counterparty identities. A consolidation adjustment never edits source Books. Treasury does not make statutory appropriations or legal determinations; no remit, borrow or move money. Expose declared child interfaces: `government_entity_reference.rs`, `grants_reference.rs`, `intergovernmental_transfer.rs`, `public_sector_consolidation.rs`, `revenue_sharing_reference.rs`. Import is inert and cannot approve or move money.

Reconciliation rule: intergovernmental records retain origin and recipient jurisdiction references without assuming matched confirmations; direct owner interfaces are exactly government_entity_reference.rs, intergovernmental_transfer.rs, grants_reference.rs, revenue_sharing_reference.rs, public_sector_consolidation.rs. Merely importing the facade has no effects.

Exact direct planned child contracts: `government_entity_reference.rs.md`, `grants_reference.rs.md`, `intergovernmental_transfer.rs.md`, `public_sector_consolidation.rs.md`, `revenue_sharing_reference.rs.md`.

# Integration

```text
qualified public mandates, Accounting and corporate scope evidence
   ↓
sovereign treasury / intergovernmental module surface
   ↓
sovereign or consolidated cash evidence
```

Preserve original source identity and scoped operation; provider observation, external settlement, reconciliation, and durable accounting effect are distinct.

# Scalability

No semantic limit is imposed on eligible sovereign treasury / intergovernmental module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `FiscalPeriodUnknown`, `CounterpartyUnverified`, `RestrictedFunds`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `CountryOrEntityId`, `FiscalPeriod`, `Scope`, `SnapshotId`, `Currency`, `RestrictionRef`, `PairRef`, `OwnerReceipt`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Two grant-transfer observations have different source authority reference IDs and same displayed amount; they remain unlinked in read view.

Case trace: [q](../../../TREASURY-ACCEPTANCE-157.md#q).

Apply [Q](../../../TREASURY-ACCEPTANCE-157.md#q) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
