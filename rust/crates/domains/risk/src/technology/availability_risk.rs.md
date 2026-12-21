# Ownership

This file owns the availability risk contract for Risk `technology`. The planned target `src/technology/availability_risk.rs` appears in the [pinned master](../../RISK-DESIGN.md) at source line 562.

Exact planned placement: [pinned master](../../RISK-DESIGN.md) at source line 562; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own vulnerability testing, automated interventions, security operations, transactions, Accounting recognition or legal findings.

# Invariants

Separate reviewed business observations from conclusions. Do not infer legal compliance, causal impact or approval from a classification label or missed evidence. For availability risk, bind the technology record to its stable scope, source edition and effective interval. A linked record cannot establish a downstream fact without independent evidence.

Reconciliation rule: Record a supplied administrative availability assessment as a descriptor, preserving original observed interval references and scope independently of its review status.

# Integration

```text
authorized business and impact observations
   ↓
availability risk
   ↓
scoped qualitative review
```

Preserve original scoped source and exact evidence; proposed, registered, measured, recognized, settled, and independently posted are distinct.

# Scalability

No semantic limit is imposed on eligible availability risk work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `EvidenceIncomplete`, `ClassificationUnqualified`, `ReviewRequired`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `source_event_id`, `classification_ref`, `scope_id`, `scenario_basis`, `evidence_status`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): A toy spreadsheet catalogue references assessment A1 and observed downtime D2 but review absent; return both references and review unknown.

Apply [R03](../../RISK-ACCEPTANCE-171.md#r03) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
