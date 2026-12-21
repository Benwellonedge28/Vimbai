<!-- Multimodal payload validation contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the payload validation contract for Multimodal `recognition/qr`. The planned target `src/recognition/qr/payload_validation.rs` appears in the pinned master at source line 1050.

# Does not own

This file does not own issued documents, Book roles, legal or accounting interpretation, cash movement, arbitrary provider actions or ledger posting; no actions or permissions are applied by this read model; no external dispatch, physical control, or financial effect.

# Invariants

Observed text, normalized candidate and accepted value are independent. Poor or conflicting evidence remains unresolved; never replace unknown currency/amount with zero. For payload validation, bind the recognition / qr record to approved scope, version and original evidence. A typed attachment or request is data, never an authorization or command.

# Integration

~~~text
versioned media derivative and approved recognition outcome
   ↓
Multimodal payload validation contract
   ↓
human correction and structured proposal
~~~

# Scalability

No semantic limit is imposed on eligible payload validation work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `AmbiguousField`, `ConfidenceUnavailable`, `IncompleteEvidence`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `span_ref`, `observed_value`, `normalized_value`, `confidence_kind`, `extractor_revision`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** Two observed invoice totals disagree: retain both linked spans, mark unresolved and require review before any accounting handoff. Verify the payload validation result tracks its own scoped evidence; an unavailable owner result stays unresolved.
