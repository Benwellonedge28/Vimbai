# Ownership

This file owns the verification module surface contract for Treasury `verification`. The planned target `src/verification/mod.rs` appears in the [pinned master](../../TREASURY-DESIGN.md) at source line 1148.

# Does not own

This file does not own bank custody or payment execution, qualified source observations, Accounting recognition, Ledger posting, investment trades or regulatory decisions.

# Invariants

Governed limits and reports apply to authorized evidence; keep observed, projected and received separate. Reviewed report or policy trigger does not execute external actions or establish conformance. Limit disclosure to current scope. Expose declared child interfaces: `cash_position_verification.rs`, `forecast_verification.rs`, `funding_verification.rs`, `historical_verification.rs`, `liquidity_verification.rs`, `policy_verification.rs`, `reproducibility.rs`, `transfer_verification.rs`. Import is inert and cannot approve or move money.

Facade preserves exact evidence links and reproducibility for cash_position_verification and historical_verification; partial input cannot be represented as full verification.

# Integration

```text
qualified operator policy, owner evidence and scoped snapshots
   ↓
verification module surface
   ↓
approved treasury control and reports
```

Preserve original source identity and scoped operation; provider observation, external settlement, reconciliation, and durable accounting effect are distinct.

# Scalability

No semantic limit is imposed on eligible verification module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `PolicyUnqualified`, `CoverageMissing`, `ScopeMismatch`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `PolicyId`, `Edition`, `Scope`, `Cutoff`, `Snapshot`, `AuthorityRef`, `Completeness`, `PublicationStatus`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Report has USD100 verified and one missing balance; verification remains incomplete even when aggregate equals prior report total.

Apply [S](../../TREASURY-ACCEPTANCE-157.md#s) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
