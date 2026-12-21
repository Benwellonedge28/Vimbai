<!-- Multimodal evidence contributions contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the evidence contributions contract for Multimodal `collaboration`. The planned target `src/collaboration/evidence_contributions.rs` appears in the pinned master at source line 1983.

# Does not own

This file does not own issued documents, Book roles, legal or accounting interpretation, cash movement, arbitrary provider actions or ledger posting; no actions or permissions are applied by this read model; no external dispatch, physical control, or financial effect.

# Invariants

Correction appends and identifies source evidence; a prior approval cannot apply to a material edit. A review or organized status does not independently prove posting. For evidence contributions, distinguish proposed, scoped, qualified and applied states. Require independently owned evidence for effects, not a transport or predictor label.

# Integration

~~~text
authorized revision edit or read acceptance
   ↓
Multimodal evidence contributions contract
   ↓
document owner and Accounting draft intake
~~~

# Scalability

No semantic limit is imposed on eligible evidence contributions work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ReviewStale`, `RevisionMismatch`, `PostingUnknown`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `capture_revision`, `correction_ref`, `review_ref`, `accepted_value`, `durable_receipt_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** Correct USD150 to USD105; preserve original observation and correction. Approval of the old evidence cannot post the new amount and review creates only a draft candidate. Verify the evidence contributions result tracks its own scoped evidence; an unavailable owner result stays unresolved.
