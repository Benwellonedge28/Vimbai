<!-- Domains/Multimodal serialization contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the serialization contract for Multimodal `representation`. The planned target `src/representation/serialization.rs` appears in the pinned master at source line 1293.

# Does not own

This file does not own issued documents, Book roles, legal or accounting interpretation, cash movement, arbitrary provider actions or ledger posting; no external dispatch, authority change, or financial effect.

# Invariants

Observed text, normalized candidate and accepted value are independent. Poor or conflicting evidence remains unresolved; never replace unknown currency/amount with zero. For serialization, qualify declared version, type and configured input budget before materialization. Follow the approved codec, preserve unsupported states, and never accept partial capture as complete.

# Integration

~~~text
versioned media derivative and approved recognition outcome
   ↓
Domains/Multimodal serialization contract
   ↓
human correction and structured proposal
~~~

# Scalability

No semantic limit is imposed on eligible serialization work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `AmbiguousField`, `ConfidenceUnavailable`, `IncompleteEvidence`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `span_ref`, `observed_value`, `normalized_value`, `confidence_kind`, `extractor_revision`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** Two observed invoice totals disagree: retain both linked spans, mark unresolved and require review before any accounting handoff. Verify the serialization result tracks its own scoped evidence; an unavailable owner result stays unresolved.
