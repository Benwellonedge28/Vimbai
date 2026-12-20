<!-- Risk payment risk contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the payment risk contract for Risk `tax`. The planned target `src/tax/payment_risk.rs` appears in the pinned master at source line 616.

# Does not own

This file does not own vulnerability testing, automated interventions, security operations, transactions, Accounting recognition or legal findings; no underwriting, credit decision, external dispatch, physical control, or financial effect.

# Invariants

Separate reviewed business observations from conclusions. Do not infer legal compliance, causal impact or approval from a classification label or missed evidence. For payment risk, preserve exact amount/currency and distinguish decision, independent observed settlement and qualified posting. Match owner receipt to original operation before changing verified outcome.

# Integration

~~~text
authorized business and impact observations
   ↓
Risk payment risk contract
   ↓
scoped qualitative review
~~~

# Scalability

No semantic limit is imposed on eligible payment risk work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `EvidenceIncomplete`, `ClassificationUnqualified`, `ReviewRequired`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `source_event_id`, `classification_ref`, `scope_id`, `scenario_basis`, `evidence_status`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** A supplier risk survey is missing responses; keep the assessment incomplete and do not report compliance established. Verify the payment risk result tracks its own scoped evidence; an unavailable owner result stays unresolved.
