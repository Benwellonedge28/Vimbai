# Ownership

This file owns the debt management / servicing module surface contract for Treasury `debt_management/servicing`. The planned target `src/debt_management/servicing/mod.rs` appears in the [pinned master](../../../TREASURY-DESIGN.md) at source line 544.

Exact repository placement verified against [pinned master](../../../TREASURY-DESIGN.md) line 544 for `rust/crates/domains/treasury/src/debt_management/servicing/mod.rs`. Planned design only, not implementation evidence.

# Does not own

This file does not own bank custody or payment execution, qualified source observations, Accounting recognition, Ledger posting, investment trades or regulatory decisions.

# Invariants

Keep offered limit, borrowing authority, draw, disbursement and debt service separately evidenced. No payment, order, draw, pledge or settlement execution. Finance costs require existing owner basis; do not assume release of collateral from expected repayment. Expose declared child interfaces: `debt_service_coverage.rs`, `debt_service_schedule_reference.rs`, `interest_payment_requirement.rs`, `principal_payment_requirement.rs`, `servicing_reconciliation.rs`, `upcoming_maturity.rs`. Import is inert and cannot approve or move money.

Reconciliation rule: servicing reports preserve scheduled and observed events without authoring owner balance changes; direct owner interfaces are exactly debt_service_schedule_reference.rs, principal_payment_requirement.rs, interest_payment_requirement.rs, upcoming_maturity.rs, debt_service_coverage.rs, servicing_reconciliation.rs. Merely importing the facade has no effects.

Exact direct planned child contracts: `debt_service_coverage.rs.md`, `debt_service_schedule_reference.rs.md`, `interest_payment_requirement.rs.md`, `principal_payment_requirement.rs.md`, `servicing_reconciliation.rs.md`, `upcoming_maturity.rs.md`.

# Integration

```text
qualified liabilities, facility and instrument evidence
   ↓
debt management / servicing module surface
   ↓
non-executing debt and funding plan review
```

Preserve original source identity and scoped operation; provider observation, external settlement, reconciliation, and durable accounting effect are distinct.

# Scalability

No semantic limit is imposed on eligible debt management / servicing module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ExposureUnverified`, `TermsStale`, `SettlementMissing`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `FacilityId`, `InstrumentRef`, `AuthorityRef`, `DrawStatus`, `Amount`, `Currency`, `ServiceDate`, `SettlementEvidence`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): A scheduled instalment and imported receipt carry same amount but differing obligation IDs; servicing reader reports unlinked receipt, not a serviced instalment.

Case trace: [m](../../../TREASURY-ACCEPTANCE-157.md#m).

Apply [M](../../../TREASURY-ACCEPTANCE-157.md#m) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
