# Ownership

This file owns the treasury policy / definitions module surface contract for Treasury `treasury_policy/definitions`. The planned target `src/treasury_policy/definitions/mod.rs` appears in the [pinned master](../../../TREASURY-DESIGN.md) at source line 703.

Exact repository placement verified against [pinned master](../../../TREASURY-DESIGN.md) line 703 for `rust/crates/domains/treasury/src/treasury_policy/definitions/mod.rs`. Planned design only, not implementation evidence.

# Does not own

This file does not own bank custody or payment execution, qualified source observations, Accounting recognition, Ledger posting, investment trades or regulatory decisions.

# Invariants

Governed limits and reports apply to authorized evidence; keep observed, projected and received separate. Reviewed report or policy trigger does not execute external actions or establish conformance. Limit disclosure to current scope. Expose declared child interfaces: `policy_category.rs`, `policy_effective_time.rs`, `policy_resolution.rs`, `policy_scope.rs`, `policy_version.rs`, `treasury_policy.rs`. Import is inert and cannot approve or move money.

Reconciliation rule: policy catalogue preserves policy edition and scope; viewing does not publish or approve a policy; direct owner interfaces are exactly treasury_policy.rs, policy_category.rs, policy_scope.rs, policy_version.rs, policy_effective_time.rs, policy_resolution.rs. Merely importing the facade has no effects.

Exact direct planned child contracts: `policy_category.rs.md`, `policy_effective_time.rs.md`, `policy_resolution.rs.md`, `policy_scope.rs.md`, `policy_version.rs.md`, `treasury_policy.rs.md`.

# Integration

```text
qualified operator policy, owner evidence and scoped snapshots
   ↓
treasury policy / definitions module surface
   ↓
approved treasury control and reports
```

Preserve original source identity and scoped operation; provider observation, external settlement, reconciliation, and durable accounting effect are distinct.

# Scalability

No semantic limit is imposed on eligible treasury policy / definitions module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `PolicyUnqualified`, `CoverageMissing`, `ScopeMismatch`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `PolicyId`, `Edition`, `Scope`, `Cutoff`, `Snapshot`, `AuthorityRef`, `Completeness`, `PublicationStatus`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Two fictional editions with same label but different effective dates return separately; no active designation inferred from edition title.

Case trace: [s](../../../TREASURY-ACCEPTANCE-157.md#s).

Apply [S](../../../TREASURY-ACCEPTANCE-157.md#s) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
