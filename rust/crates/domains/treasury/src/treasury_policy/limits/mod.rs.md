# Ownership

This file owns the treasury policy / limits module surface contract for Treasury `treasury_policy/limits`. The planned target `src/treasury_policy/limits/mod.rs` appears in the [pinned master](../../../TREASURY-DESIGN.md) at source line 712.

Exact repository placement verified against [pinned master](../../../TREASURY-DESIGN.md) line 712 for `rust/crates/domains/treasury/src/treasury_policy/limits/mod.rs`. Planned design only, not implementation evidence.

# Does not own

This file does not own bank custody or payment execution, qualified source observations, Accounting recognition, Ledger posting, investment trades or regulatory decisions.

# Invariants

Governed limits and reports apply to authorized evidence; keep observed, projected and received separate. Reviewed report or policy trigger does not execute external actions or establish conformance. Limit disclosure to current scope. Expose declared child interfaces: `borrowing_limit.rs`, `cash_limit.rs`, `concentration_limit.rs`, `counterparty_limit.rs`, `currency_limit.rs`, `custom_limit.rs`, `funding_limit.rs`, `hedge_limit.rs`, `treasury_limit.rs`. Import is inert and cannot approve or move money.

Reconciliation rule: limit descriptor distinguishes a recorded bound from a missing or invalid bound in configuration metadata; direct owner interfaces are exactly treasury_limit.rs, cash_limit.rs, funding_limit.rs, borrowing_limit.rs, counterparty_limit.rs, currency_limit.rs, concentration_limit.rs, hedge_limit.rs, custom_limit.rs. Merely importing the facade has no effects.

Exact direct planned child contracts: `borrowing_limit.rs.md`, `cash_limit.rs.md`, `concentration_limit.rs.md`, `counterparty_limit.rs.md`, `currency_limit.rs.md`, `custom_limit.rs.md`, `funding_limit.rs.md`, `hedge_limit.rs.md`, `treasury_limit.rs.md`.

# Integration

```text
qualified operator policy, owner evidence and scoped snapshots
   ↓
treasury policy / limits module surface
   ↓
approved treasury control and reports
```

Preserve original source identity and scoped operation; provider observation, external settlement, reconciliation, and durable accounting effect are distinct.

# Scalability

No semantic limit is imposed on eligible treasury policy / limits module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `PolicyUnqualified`, `CoverageMissing`, `ScopeMismatch`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `PolicyId`, `Edition`, `Scope`, `Cutoff`, `Snapshot`, `AuthorityRef`, `Completeness`, `PublicationStatus`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): A fixture limit record explicitly zero and another missing bound remain zero and unavailable respectively; no decision or financial action occurs.

Case trace: [s](../../../TREASURY-ACCEPTANCE-157.md#s).

Apply [S](../../../TREASURY-ACCEPTANCE-157.md#s) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
