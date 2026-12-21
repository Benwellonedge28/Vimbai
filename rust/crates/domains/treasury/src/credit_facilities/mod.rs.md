# Ownership

This file owns the credit facilities module surface contract for Treasury `credit_facilities`. The planned target `src/credit_facilities/mod.rs` appears in the [pinned master](../../TREASURY-DESIGN.md) at pinned source line 571.

# Does not own

This file does not own bank custody or payment execution, qualified source observations, Accounting recognition, Ledger posting, investment trades or regulatory decisions.

# Invariants

Keep offered limit, borrowing authority, draw, disbursement and debt service separately evidenced. No payment, order, draw, pledge or settlement execution. Finance costs require existing owner basis; do not assume release of collateral from expected repayment. Expose declared child interfaces: `borrowing_base_reference.rs`, `committed_facility.rs`, `drawdown_proposal.rs`, `facility_availability.rs`, `facility_expiry.rs`, `facility_monitoring.rs`, `facility_reference.rs`, `facility_utilization.rs`, `overdraft_facility.rs`, `revolving_facility.rs`, `uncommitted_facility.rs`. Import is inert and cannot approve or move money.

Limit, qualified draw, and nominal unused capacity have independent evidence.

# Integration

```text
qualified liabilities, facility and instrument evidence
   ↓
credit facilities module surface
   ↓
non-executing debt and funding plan review
```

Preserve original source identity and scoped operation; provider observation, external settlement, reconciliation, and durable accounting effect are distinct.

# Scalability

No semantic limit is imposed on eligible credit facilities module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ExposureUnverified`, `TermsStale`, `SettlementMissing`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `FacilityId`, `InstrumentRef`, `AuthorityRef`, `DrawStatus`, `Amount`, `Currency`, `ServiceDate`, `SettlementEvidence`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Represent 1000 approved and 200 drawn as separate fields; nominal 800 stays noncash and no draw request emitted.

Original acceptance context: Apply [M](../../TREASURY-ACCEPTANCE-157.md#m) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
