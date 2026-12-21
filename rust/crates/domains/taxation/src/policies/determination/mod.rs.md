# Ownership

This file owns the policies / determination module surface contract for Taxation `policies/determination`. The planned target `src/policies/determination/mod.rs` appears in the [pinned master](../../../TAXATION-DESIGN.md) at source line 3004.

Exact planned location: [pinned master](../../../TAXATION-DESIGN.md) line 3004; design only, not implementation or execution evidence.

# Does not own

This file does not own tax laws, binding legal interpretation, government acceptance, payment execution, Accounting recognition, Ledger posting or grants. It supplies qualified tax computations and evidence references only.

# Invariants

Sufficiency, presence, integrity and authority are separate. Require current scoped permission and approved revision; prior grant or correct format does not qualify protected disclosure. Incomplete populations or unknown obligations cannot prove full compliance. Expose mapped local interfaces: `applicability_policy.rs`, `rate_resolution_policy.rs`, `rounding_policy.rs`, `uncertainty_policy.rs`. Importing them does not activate policy or perform an external action.

Reconciliation rule: Determination policy metadata preserves supplied edition and scope without inventing legal classification. Exact direct child contracts: `applicability_policy.rs`, `rate_resolution_policy.rs`, `rounding_policy.rs`, `uncertainty_policy.rs`.

# Integration

```text
current scoped approved policy and original evidence
   ↓
policies / determination module surface
   ↓
authorized tax controls and review
```

Preserve original scoped source and exact evidence; approved policy, observed evidence, regulatory acceptance, payment and posted effects are distinct.

# Scalability

No semantic limit is imposed on eligible policies / determination module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ScopeRevoked`, `EvidenceMissing`, `PolicyUnqualified`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `PolicyEdition`, `Scope`, `ActorRef`, `IssuerRef`, `SourceRevision`, `ApprovalRef`, `EvidenceCoverage`, `Outcome`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Record R1 references edition E1; E2 is newer but no source reassessment, keep E1 in R1.

Apply [H](../../../TAXATION-ACCEPTANCE-162.md#h) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
