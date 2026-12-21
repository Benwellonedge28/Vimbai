<!-- Domains/Multimodal document templates contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the document templates contract for Multimodal `correction/learning`. The planned target `src/correction/learning/document_templates.rs` appears in the pinned master at source line 1519.

# Does not own

This file does not own issued documents, Book roles, legal or accounting interpretation, cash movement, arbitrary provider actions or ledger posting; no external dispatch, authority change, or financial effect.

# Invariants

Correction appends and identifies source evidence; a prior approval cannot apply to a material edit. A review or organized status does not independently prove posting. For document templates, bind the correction / learning record to approved scope, version and original evidence. A typed attachment or request is data, never an authorization or command.

# Integration

~~~text
authorized revision edit or read acceptance
   ↓
Domains/Multimodal document templates contract
   ↓
document owner and Accounting draft intake
~~~

# Scalability

No semantic limit is imposed on eligible document templates work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ReviewStale`, `RevisionMismatch`, `PostingUnknown`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `capture_revision`, `correction_ref`, `review_ref`, `accepted_value`, `durable_receipt_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** Correct USD150 to USD105; preserve original observation and correction. Approval of the old evidence cannot post the new amount and review creates only a draft candidate. Verify the document templates result tracks its own scoped evidence; an unavailable owner result stays unresolved.
