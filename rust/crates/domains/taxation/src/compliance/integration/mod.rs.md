# Ownership

This file owns the compliance / integration module surface contract for Taxation `compliance/integration`. The planned target `src/compliance/integration/mod.rs` appears in the [pinned master](../../../TAXATION-DESIGN.md) at source line 2147.

Exact planned location: [pinned master](../../../TAXATION-DESIGN.md) line 2147; design only, not implementation or execution evidence.

# Does not own

This file does not own tax laws, binding legal interpretation, government acceptance, payment execution, Accounting recognition, Ledger posting or grants. It supplies qualified tax computations and evidence references only.

# Invariants

Sufficiency, presence, integrity and authority are separate. Require current scoped permission and approved revision; prior grant or correct format does not qualify protected disclosure. Incomplete populations or unknown obligations cannot prove full compliance. Expose mapped local interfaces: `compliance_evidence.rs`, `enterprise_compliance_binding.rs`, `regulatory_requirement_binding.rs`, `remediation_binding.rs`, `risk_assessment_binding.rs`. Importing them does not activate policy or perform an external action.

Reconciliation rule: Integration facade retains separately issued external evidence references keyed to original owner and revision. Exact direct child contracts: `compliance_evidence.rs`, `enterprise_compliance_binding.rs`, `regulatory_requirement_binding.rs`, `remediation_binding.rs`, `risk_assessment_binding.rs`. Future child design only; existing flat source remains sole active root until separately reviewed atomic compatibility migration.

# Integration

```text
current scoped approved policy and original evidence
   ↓
compliance / integration module surface
   ↓
authorized tax controls and review
```

Preserve original scoped source and exact evidence; approved policy, observed evidence, regulatory acceptance, payment and posted effects are distinct.

# Scalability

No semantic limit is imposed on eligible compliance / integration module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ScopeRevoked`, `EvidenceMissing`, `PolicyUnqualified`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `PolicyEdition`, `Scope`, `ActorRef`, `IssuerRef`, `SourceRevision`, `ApprovalRef`, `EvidenceCoverage`, `Outcome`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Three fictional evidence references from distinct owners retain exact owner IDs with no new assessment or settlement effect.

Apply [H](../../../TAXATION-ACCEPTANCE-162.md#h) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
