# Ownership

This file owns the debt management / portfolio module surface contract for Treasury `debt_management/portfolio`. The planned target `src/debt_management/portfolio/mod.rs` appears in the [pinned master](../../../TREASURY-DESIGN.md) at source line 535.

Exact repository placement verified against [pinned master](../../../TREASURY-DESIGN.md) line 535 for `rust/crates/domains/treasury/src/debt_management/portfolio/mod.rs`. Planned design only, not implementation evidence.

# Does not own

This file does not own bank custody or payment execution, qualified source observations, Accounting recognition, Ledger posting, investment trades or regulatory decisions.

# Invariants

Keep offered limit, borrowing authority, draw, disbursement and debt service separately evidenced. No payment, order, draw, pledge or settlement execution. Finance costs require existing owner basis; do not assume release of collateral from expected repayment. Expose declared child interfaces: `debt_portfolio.rs`, `debt_portfolio_summary.rs`, `instrument_reference.rs`, `lender_reference.rs`, `liability_reference.rs`, `outstanding_debt_inputs.rs`. Import is inert and cannot approve or move money.

Reconciliation rule: portfolio records use scoped obligation identities, not lender nicknames; direct owner interfaces are exactly debt_portfolio.rs, liability_reference.rs, lender_reference.rs, instrument_reference.rs, outstanding_debt_inputs.rs, debt_portfolio_summary.rs. Merely importing the facade has no effects.

Exact direct planned child contracts: `debt_portfolio.rs.md`, `debt_portfolio_summary.rs.md`, `instrument_reference.rs.md`, `lender_reference.rs.md`, `liability_reference.rs.md`, `outstanding_debt_inputs.rs.md`.

# Integration

```text
qualified liabilities, facility and instrument evidence
   ↓
debt management / portfolio module surface
   ↓
non-executing debt and funding plan review
```

Preserve original source identity and scoped operation; provider observation, external settlement, reconciliation, and durable accounting effect are distinct.

# Scalability

No semantic limit is imposed on eligible debt management / portfolio module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ExposureUnverified`, `TermsStale`, `SettlementMissing`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `FacilityId`, `InstrumentRef`, `AuthorityRef`, `DrawStatus`, `Amount`, `Currency`, `ServiceDate`, `SettlementEvidence`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Two fictitious obligations share lender name L but distinct currencies and IDs; list keeps two records without pooling their amounts.

Case trace: [m](../../../TREASURY-ACCEPTANCE-157.md#m).

Apply [M](../../../TREASURY-ACCEPTANCE-157.md#m) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
