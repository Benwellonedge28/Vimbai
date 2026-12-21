# Ownership

This file owns the treasury policy / enforcement module surface contract for Treasury `treasury_policy/enforcement`. The planned target `src/treasury_policy/enforcement/mod.rs` appears in the [pinned master](../../../TREASURY-DESIGN.md) at source line 724.

Exact repository placement verified against [pinned master](../../../TREASURY-DESIGN.md) line 724 for `rust/crates/domains/treasury/src/treasury_policy/enforcement/mod.rs`. Planned design only, not implementation evidence.

# Does not own

This file does not own bank custody or payment execution, qualified source observations, Accounting recognition, Ledger posting, investment trades or regulatory decisions.

# Invariants

Governed limits and reports apply to authorized evidence; keep observed, projected and received separate. Reviewed report or policy trigger does not execute external actions or establish conformance. Limit disclosure to current scope. Expose declared child interfaces: `evaluation_history.rs`, `exception_reference.rs`, `limit_utilization.rs`, `policy_breach.rs`, `policy_evaluation.rs`, `remediation_requirement.rs`. Import is inert and cannot approve or move money.

Reconciliation rule: enforcement descriptor lists historical outcome references only, never executes authority decisions; direct owner interfaces are exactly policy_evaluation.rs, limit_utilization.rs, policy_breach.rs, exception_reference.rs, remediation_requirement.rs, evaluation_history.rs. Merely importing the facade has no effects.

Exact direct planned child contracts: `evaluation_history.rs.md`, `exception_reference.rs.md`, `limit_utilization.rs.md`, `policy_breach.rs.md`, `policy_evaluation.rs.md`, `remediation_requirement.rs.md`.

# Integration

```text
qualified operator policy, owner evidence and scoped snapshots
   ↓
treasury policy / enforcement module surface
   ↓
approved treasury control and reports
```

Preserve original source identity and scoped operation; provider observation, external settlement, reconciliation, and durable accounting effect are distinct.

# Scalability

No semantic limit is imposed on eligible treasury policy / enforcement module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `PolicyUnqualified`, `CoverageMissing`, `ScopeMismatch`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `PolicyId`, `Edition`, `Scope`, `Cutoff`, `Snapshot`, `AuthorityRef`, `Completeness`, `PublicationStatus`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Completed external review reference X and pending local review Y remain distinct in reader; reading neither changes status nor grants permission.

Case trace: [s](../../../TREASURY-ACCEPTANCE-157.md#s).

Apply [S](../../../TREASURY-ACCEPTANCE-157.md#s) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
