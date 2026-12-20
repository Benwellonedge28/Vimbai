<!-- Fraud Risk Reference; planned design only, no implementation claimed. -->

# Ownership

This file owns the fraud risk reference contract within Audit `audit_risk`. Planned target `src/audit_risk/fraud_risk_reference.rs` appears in the [pinned master](../../AUDIT-DESIGN.md) at source line 916. The pinned owner design declares `src/audit_risk/fraud_risk_reference.rs` at line 916.

# Does not own

This file does not own accounting recognition, source record mutation, ledger posting, financial settlement, access grants, regulatory rules, or reusable statistical or cryptographic primitives.

# Invariants

Keep materiality, risk flags and numerical thresholds separate from observed misstatements. Require reviewed method and exact currency basis. A risk/analytics/Intelligence signal is not a finding without evaluation, nor an authorized repair. Fraud risk reference retains qualified owner, subject, edition, origin, applicable coverage and review result. Evidence known to exist is not automatically sufficient or disclosable.

# Integration

~~~text
qualified assumptions, exact observations and methodology owners
   ↓
Fraud Risk Reference
   ↓
materiality and risk review
~~~

# Scalability

No semantic limit is imposed on eligible fraud risk reference inputs. Apply explicit budgets and snapshot-scoped cursors, report incomplete coverage, and never silently truncate an assurance result.

# Determinism

Pin scope, criteria and source revision; retain authoritative record times separately from asserted effective dates. Use stable scoped ordering and record method edition and seed where selection applies.

# Resource safety

Use safe Rust and cooperative cancellation, bounded collection/export resources, isolated fixtures and protected evidence references. Release local guards before owner lookups; secrets or private evidence must not leak through diagnostics.

# Errors

Return `MethodMissing`, `CurrencyMismatch`, `SourceUnverified`, `Inconclusive`, `BudgetExceeded` as applicable. Missing owner evidence, rejected authority and unknown state cannot become a pass.

# Serialization

Version `MethodEdition`, `BaseValueRef`, `ExactAmount`, `Currency`, `AssessmentId`, `UncertaintyRef`, `AssuranceStatus`. Use lossless exact amount/currency, explicit time basis, original scoped identity and evidence status when applicable. Serialize references instead of confidential source material unless the destination is specifically qualified.

# Testing

**Proposed; NotRun.** NotRun. Two flagged items total USD 600 in the fixture, but only one USD 400 item is a supported misstatement. Report USD 400 confirmed and USD 200 unverified, not USD 600 confirmed. In the fraud risk reference projection verify: Keep materiality, risk flags and numerical thresholds separate from observed misstatements. No owner state changes when inspecting the result.
