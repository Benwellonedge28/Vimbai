# Ownership

This file owns the funding module surface contract for Treasury `funding`. The planned target `src/funding/mod.rs` appears in the [pinned master](../../TREASURY-DESIGN.md) at source line 515.

# Does not own

This file does not own bank custody or payment execution, qualified source observations, Accounting recognition, Ledger posting, investment trades or regulatory decisions.

# Invariants

Keep offered limit, borrowing authority, draw, disbursement and debt service separately evidenced. No payment, order, draw, pledge or settlement execution. Finance costs require existing owner basis; do not assume release of collateral from expected repayment. Expose declared child interfaces: `emergency_funding.rs`, `external_funding.rs`, `funding_approval_reference.rs`, `funding_comparison.rs`, `funding_cost_inputs.rs`, `funding_diversification.rs`, `funding_monitoring.rs`, `funding_proposal.rs`, `funding_requirement.rs`, `funding_source.rs`, `funding_strategy.rs`, `internal_funding.rs`, `long_term_funding.rs`, `short_term_funding.rs`. Import is inert and cannot approve or move money.

Facade distinguishes funding_requirement, funding_source and funding_approval_reference from independently evidenced draws and recorded cash position.

# Integration

```text
qualified liabilities, facility and instrument evidence
   ↓
funding module surface
   ↓
non-executing debt and funding plan review
```

Preserve original source identity and scoped operation; provider observation, external settlement, reconciliation, and durable accounting effect are distinct.

# Scalability

No semantic limit is imposed on eligible funding module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ExposureUnverified`, `TermsStale`, `SettlementMissing`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `FacilityId`, `InstrumentRef`, `AuthorityRef`, `DrawStatus`, `Amount`, `Currency`, `ServiceDate`, `SettlementEvidence`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): A USD1000 facility reference with USD200 confirmed draws displays USD1000 limit and USD200 drawn, with no balance increase inferred from the unused USD800.

Apply [M](../../TREASURY-ACCEPTANCE-157.md#m) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
