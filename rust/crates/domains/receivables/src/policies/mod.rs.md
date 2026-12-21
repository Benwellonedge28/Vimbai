# Ownership

This file owns the policies module surface contract for Receivables `policies`. The planned target `src/policies/mod.rs` appears in the [pinned master](../../RECEIVABLES-DESIGN.md) at source line 2707.

Exact repository placement verified against [pinned master](../../RECEIVABLES-DESIGN.md) line 2707 for `rust/crates/domains/receivables/src/policies/mod.rs`. Planned design only, not implementation evidence.

# Does not own

This file does not own billing/issue authority, bank observations, provider settlement, Accounting recognition, Ledger posting, grants or external collection. It never moves money.

# Invariants

Revalidate authorization and accessible fields at effect and disclosure. A flag, approval, receipt or mandate is scoped to one decision and does not prove fraud, grant access or initiate collection. Retain minimal protected evidence. Expose declared child interfaces: `collections/`, `credit/`, `impairment/`, `policy_effective_date.rs`, `policy_registry.rs`, `policy_resolution.rs`, `policy_validation.rs`, `policy_version.rs`, `receivable_policy.rs`, `settlement/`. Import is inert and cannot approve or move money.

Reconciliation rule: policy reader returns original approved or draft record metadata by edition without adopting it as law or authorization; direct owner interfaces are exactly receivable_policy.rs, policy_registry.rs, policy_resolution.rs, policy_version.rs, policy_effective_date.rs, policy_validation.rs, credit/mod.rs, settlement/mod.rs, impairment/mod.rs, collections/mod.rs. Merely importing the facade has no effects.

Exact direct planned child contracts: `collections/mod.rs.md`, `credit/mod.rs.md`, `impairment/mod.rs.md`, `policy_effective_date.rs.md`, `policy_registry.rs.md`, `policy_resolution.rs.md`, `policy_validation.rs.md`, `policy_version.rs.md`, `receivable_policy.rs.md`, `settlement/mod.rs.md`.

# Integration

```text
authorized policy and qualified source evidence
   ↓
policies module surface
   ↓
least-privilege controls and independent review
```

Preserve original scoped source and exact evidence; observation, external settlement, accepted allocation and durable posting are distinct.

# Scalability

No semantic limit is imposed on eligible policies module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ApprovalStale`, `ScopeDenied`, `EvidenceUnqualified`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `GrantRef`, `PolicyEdition`, `Purpose`, `CounterpartyScope`, `ApprovalRef`, `SourceEvidence`, `Status`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Two policy editions share name P and differ draft versus supplied-approved metadata; reader returns both statuses and no effect on balances.

Case trace: [h](../../RECEIVABLES-ACCEPTANCE-158.md#h).

Apply [H](../../RECEIVABLES-ACCEPTANCE-158.md#h) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
