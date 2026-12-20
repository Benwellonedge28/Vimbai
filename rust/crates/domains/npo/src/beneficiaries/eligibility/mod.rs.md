<!-- Src Beneficiaries Eligibility composition boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns the src beneficiaries eligibility module surface and declared child composition, including `appeal.rs`, `eligibility_evidence.rs`, `eligibility_policy.rs`, `needs_assessment.rs`, `selection_decision.rs`. The pinned owner design declares `src/beneficiaries/eligibility/mod.rs` at line 1190.

# Does not own

This file does not own reinterpreting child records, system-wide authority, or external effects on import.

# Invariants

Eligibility, planned participation and verified delivery are distinct. Never expose beneficiary or volunteer identity in public programme outputs by default. Expose the mapped local interfaces: `appeal.rs`, `eligibility_evidence.rs`, `eligibility_policy.rs`, `needs_assessment.rs`, `selection_decision.rs`, `vulnerability_assessment.rs`. Merely importing the module performs no persistence, notification or payment. Keep the previously verified interfaces `appeal.rs`, `eligibility_evidence.rs`, `eligibility_policy.rs`, `needs_assessment.rs`, `selection_decision.rs` in their declared ownership scopes. Composition does not itself apply a business effect.

# Integration

~~~text
approved programme scope and consented operational evidence
   ↓
Src Beneficiaries Eligibility composition boundary
   ↓
programme evaluation and safeguarding review
~~~

# Scalability

No semantic limit is imposed on eligible beneficiaries / eligibility module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ConsentMissing`, `EligibilityUnverified`, `DeliveryUnconfirmed`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `programme_revision`, `participant_ref`, `consent_scope`, `service_record_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. A plan targets 100 people, 70 registered and 50 verified deliveries. Report three separate counts; a later revocation blocks identity export without erasing authorized aggregate history. Exercise the composition with the verified neighboring interfaces `appeal.rs`, `eligibility_evidence.rs`, `eligibility_policy.rs`, `needs_assessment.rs`, `selection_decision.rs`. Omit one required child from the synthetic manifest to verify explicit incomplete composition; the remaining children must preserve their own contracts and no external effect occurs.
