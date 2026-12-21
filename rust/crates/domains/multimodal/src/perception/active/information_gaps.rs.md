<!-- Information Gaps completeness evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns the information gaps contract for Multimodal `perception/active`. The pinned owner design declares `src/perception/active/information_gaps.rs` at line 1195.

# Does not own

This file does not own issued documents, Book roles, legal or accounting interpretation, cash movement, arbitrary provider actions or ledger posting.

# Invariants

Observed text, normalized candidate and accepted value are independent. Poor or conflicting evidence remains unresolved; never replace unknown currency/amount with zero. For information gaps, qualify declared version, type and configured input budget before materialization. Follow the approved codec, preserve unsupported states, and never accept partial capture as complete.

# Integration

~~~text
versioned media derivative and approved recognition outcome
   ↓
Information Gaps completeness evidence
   ↓
human correction and structured proposal
~~~

# Scalability

No semantic limit is imposed on eligible information gaps work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `AmbiguousField`, `ConfidenceUnavailable`, `IncompleteEvidence`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `span_ref`, `observed_value`, `normalized_value`, `confidence_kind`, `extractor_revision`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. Two observed invoice totals disagree: retain both linked spans, mark unresolved and require review before any accounting handoff. For this typed boundary: Compare a complete local synthetic observation with a second observation missing its required owner basis. Keep the original observed values for `span_ref`, `observed_value`, `confidence_kind` distinct from the unqualified observation; do not flatten the difference to one success/default. Use a local synthetic fixture; observe no source writes.
