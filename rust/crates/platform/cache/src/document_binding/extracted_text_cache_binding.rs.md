<!-- Cache extracted text cache binding; planned design only, no implementation claimed. -->

# Ownership

This file owns the extracted text cache binding contract for Cache `document_binding`. The planned target `src/document_binding/extracted_text_cache_binding.rs` appears in the pinned master at source line 1698.

# Does not own

This file does not own source records, Book permissions, Accounting values, subscription decisions, reference semantics, business commits or authority grants; no action dispatch, authority change, live mutation or financial effect.

# Invariants

Cached balance, entitlement and alert resolution never establish owner state. Negative results require an explicit source basis, and search cannot leak protected presence after revocation. For extracted text cache binding, link the document binding record to its original source edition, scope and cutoff. Incomplete evidence may not become a qualified read or published edition.

# Integration

~~~text
independently qualified semantic records and disclosure policy
   ↓
Cache extracted text cache binding
   ↓
scoped consumers and owner evidence lookup
~~~

# Scalability

No semantic limit is imposed on eligible extracted text cache binding work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `EvidenceUnqualified`, `AccessRevoked`, `NegativeBasisUnknown`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `evidence_kind`, `source_ref`, `policy_edition`, `projection_version`, `commit_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** A cached paid or entitled label remains after owner revocation. Refuse protected action and read; a lookup for confirmed settlement uses owner records, not cache. Separately verify this extracted text cache binding read model reports unavailable rather than making an unqualified owner result appear complete.
