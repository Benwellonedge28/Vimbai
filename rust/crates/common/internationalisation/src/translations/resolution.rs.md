## As built, 2026-12-28

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

There is no Rust file for this page. Not built as files: the app's own words are in `apps/flutter/lib/core/locale/words/`, and messages in `messages/`.

# Ownership

This file owns **resolution** for `internationalisation/translations`. Planned target `src/translations/resolution.rs` appears in the [pinned design](../../INTERNATIONALISATION-DESIGN.md) at source line 1569; no existing source is replaced.


Exact planned placement: [pinned master](../../INTERNATIONALISATION-DESIGN.md) at source line 1569; design contract only, not a source implementation or execution assertion.

# Does not own

This file does not own canonical Money, currency or unit definitions, jurisdiction, authentication, business records or posting.

# Invariants

Render only validated typed arguments and approved catalogue entries with provenance; no expression execution, hidden writes or changes to identifiers. Keep resolution candidates stable under input permutation; absence and equally qualified candidates must be distinguishable.

Reconciliation rule: Translation resolution retains requested language and selected explicit fallback reference.

# Integration

```text
supplied values and validated language resources
   ↓
resolution
   ↓
localized document or user interface
```

Accept qualified input and return a versioned result or typed issue. Link source evidence without turning a successful lookup into a business decision.

# Scalability

No semantic limit is imposed on valid resolution inputs. Bound memory, CPU and I/O under selected resource policy and preserve explicit progress for multi-item requests.

# Determinism

Order by pinned catalogue, declared fallback and typed arguments. Pin input context and editions at entry; retry cannot substitute current reference data.

# Resource safety

Use safe Rust and enforce these resource rules: treat supplied text as inert and use context-specific escaping. Cancellation and exhaustion may not alter a canonical record.

# Errors

Return `ResourceMissing`, `ArgumentMismatch`, `RevisionRequired`, `BudgetExceeded` as applicable; no fallback fabricates an authorized or verified value.

# Serialization

Version the relevant boundary fields `resourceId`, `catalogueEdition`, `argumentSchema`, `localeRef`, `reviewStatus`. Exact quantities use a lossless representation. Preserve original source references and unknown statuses without leaking restricted data through diagnostics.

# Testing

File-specific acceptance (NotRun): Request locale L1 with only L2 available and no fallback policy; report unavailable rather than choosing L2.

Apply [I4](../../ACCEPTANCE-148.md#i4) once implemented. Assert resolution behaviour against its fixture including the applicable typed failure. Current result: **NotRun**.
