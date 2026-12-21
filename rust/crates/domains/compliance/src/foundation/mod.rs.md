<!-- Src Foundation composition boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns the src foundation module surface and declared child composition, including `assessment_id.rs`, `compliance_id.rs`, `compliance_scope.rs`, `compliance_status.rs`, `control_id.rs`, `control_test_id.rs`, `deficiency_id.rs`, `effective_time.rs`, `evidence_reference.rs`, `exception_id.rs`, `extensions.rs`, `finding_id.rs`, `invariants.rs`, `obligation_id.rs`, `regulation_reference.rs`, `remediation_id.rs`, `requirement_id.rs`, `revision.rs`, `submission_id.rs`. The pinned owner design declares `src/foundation/mod.rs` at line 369.

# Does not own

This file does not own reinterpreting child records, system-wide authority, or external effects on import.

# Invariants

Policy, applicable obligation, authority and owner interpretation remain distinct. Version source and temporal scope; do not provide actual regulatory or legal conclusions from a profile, label or fixture. Conflict or absent source requires review. Expose mapped local interfaces: `assessment_id.rs`, `compliance_id.rs`, `compliance_scope.rs`, `compliance_status.rs`, `control_id.rs`, `control_test_id.rs`, `deficiency_id.rs`, `effective_time.rs`, `evidence_reference.rs`, `exception_id.rs`, `extensions.rs`, `finding_id.rs`, `invariants.rs`, `obligation_id.rs`, `regulation_reference.rs`, `remediation_id.rs`, `requirement_id.rs`, `revision.rs`, `submission_id.rs`. Importing them does not activate policy or perform an external action. Keep the previously verified interfaces `assessment_id.rs`, `compliance_id.rs`, `compliance_scope.rs`, `compliance_status.rs`, `control_id.rs`, `control_test_id.rs`, `deficiency_id.rs`, `effective_time.rs`, `evidence_reference.rs`, `exception_id.rs`, `extensions.rs`, `finding_id.rs`, `invariants.rs`, `obligation_id.rs`, `regulation_reference.rs`, `remediation_id.rs`, `requirement_id.rs`, `revision.rs`, `submission_id.rs` in their declared ownership scopes. Composition does not itself apply a business effect.

# Integration

~~~text
approved policy records and qualified institutional scope
   ↓
Src Foundation composition boundary
   ↓
scoped obligation review
~~~

# Scalability

No semantic limit is imposed on eligible foundation module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ApplicabilityUnknown`, `SourceNotQualified`, `InterpretationConflict`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `AuthorityRef`, `RequirementId`, `FrameworkEdition`, `Scope`, `EffectiveTime`, `InterpretationRef`, `ApplicabilityStatus`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. The same control text appears in two framework editions needing different scopes. Without approved applicability and effective date neither qualifies a finding or grant. Exercise the composition with the verified neighboring interfaces `assessment_id.rs`, `compliance_id.rs`, `compliance_scope.rs`, `compliance_status.rs`, `control_id.rs`, `control_test_id.rs`, `deficiency_id.rs`, `effective_time.rs`, `evidence_reference.rs`, `exception_id.rs`, `extensions.rs`, `finding_id.rs`, `invariants.rs`, `obligation_id.rs`, `regulation_reference.rs`, `remediation_id.rs`, `requirement_id.rs`, `revision.rs`, `submission_id.rs`. Omit one required child from the synthetic manifest to verify explicit incomplete composition; the remaining children must preserve their own contracts and no external effect occurs.
