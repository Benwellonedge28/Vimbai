# Ownership

This file owns the regulatory requirement binding contract for Taxation `compliance/integration`. The planned target `src/compliance/integration/regulatory_requirement_binding.rs` appears in the [pinned master](../../../TAXATION-DESIGN.md) at source line 2149.

Exact planned location: [pinned master](../../../TAXATION-DESIGN.md) line 2149; design only, not implementation or execution evidence.

# Does not own

This file does not own tax laws, binding legal interpretation, government acceptance, payment execution, Accounting recognition, Ledger posting or grants. It supplies qualified tax computations and evidence references only.

# Invariants

Sufficiency, presence, integrity and authority are separate. Require current scoped permission and approved revision; prior grant or correct format does not qualify protected disclosure. Incomplete populations or unknown obligations cannot prove full compliance. Attach regulatory requirement binding to the exact compliance / integration record, retain source edition and distinguish observation, approval and independent evidence.

Reconciliation rule: Supplied requirement reference retains original issuer and edition, not a determination of applicability. Future child design only; existing flat source remains sole active root until separately reviewed atomic compatibility migration.

# Integration

```text
current scoped approved policy and original evidence
   ↓
regulatory requirement binding
   ↓
authorized tax controls and review
```

Preserve original scoped source and exact evidence; approved policy, observed evidence, regulatory acceptance, payment and posted effects are distinct.

# Scalability

No semantic limit is imposed on eligible regulatory requirement binding work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ScopeRevoked`, `EvidenceMissing`, `PolicyUnqualified`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `PolicyEdition`, `Scope`, `ActorRef`, `IssuerRef`, `SourceRevision`, `ApprovalRef`, `EvidenceCoverage`, `Outcome`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Requirement Q1 and Q2 share label but distinct editions; preserve both as supplied and applicability unknown.

Apply [H](../../../TAXATION-ACCEPTANCE-162.md#h) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
