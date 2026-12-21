# Ownership

This file owns the regulatory module surface contract for Risk `regulatory`. The planned target `src/regulatory/mod.rs` appears in the [pinned master](../../RISK-DESIGN.md) at source line 601.

# Does not own

This file does not own vulnerability testing, automated interventions, security operations, transactions, Accounting recognition or legal findings.

# Invariants

Separate reviewed business observations from conclusions. Do not infer legal compliance, causal impact or approval from a classification label or missed evidence. Expose the mapped local interfaces: `capital_requirement_reference.rs`, `compliance_requirement_reference.rs`, `noncompliance_exposure.rs`, `regulatory_change_risk.rs`, `regulatory_ratio_result.rs`, `regulatory_risk.rs`, `regulatory_risk_monitoring.rs`. Importing the module commits nothing and changes no authority.

Regulatory facade exposes independent supplied references, candidate amounts and review outcomes without legal interpretation.

# Integration

```text
authorized business and impact observations
   ↓
regulatory module surface
   ↓
scoped qualitative review
```

Preserve original scoped source and exact evidence; proposed, registered, measured, recognized, settled, and independently posted are distinct.

# Scalability

No semantic limit is imposed on eligible regulatory module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `EvidenceIncomplete`, `ClassificationUnqualified`, `ReviewRequired`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `source_event_id`, `classification_ref`, `scope_id`, `scenario_basis`, `evidence_status`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Requirement R1 links estimate USD10 and no supplied review outcome; result preserves both and displays review unknown.

Apply [R03](../../RISK-ACCEPTANCE-171.md#r03) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
