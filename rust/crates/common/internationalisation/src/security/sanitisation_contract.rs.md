## As built, 2026-12-28

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

There is no Rust file for this page. Not built yet: look-alike letters and hidden direction marks wait for the Unicode choice.

# Ownership

This file owns **sanitisation contract** for `internationalisation/security`. Planned target `src/security/sanitisation_contract.rs` appears in the [pinned design](../../INTERNATIONALISATION-DESIGN.md) at source line 1996; no existing source is replaced.

Exact repository placement verified against [pinned master](../../INTERNATIONALISATION-DESIGN.md) line 1996 for `rust/crates/common/internationalisation/src/security/sanitisation_contract.rs`. Planned design only, not implementation evidence.

# Does not own

This file does not own canonical Money, currency or unit definitions, jurisdiction, authentication, business records or posting.

# Invariants

Expose bounded diagnostic evidence about text handling without silently altering protected values or treating display equality as authorization. Return a derived display view and a diagnostic explaining changed spans; never modify protected source bytes.

Reconciliation rule: A presentation-view proposal records source edition and changed-span references separately from protected original bytes; view qualification does not replace source identity.

# Integration

```text
original text and a qualified profile
   ↓
sanitisation contract
   ↓
presentation, search and accessibility views
```

Accept qualified input and return a versioned result or typed issue. Link source evidence without turning a successful lookup into a business decision.

# Scalability

No semantic limit is imposed on valid sanitisation contract inputs. Bound memory, CPU and I/O under selected resource policy and preserve explicit progress for multi-item requests.

# Determinism

Order by original scalar sequence, explicit span unit and algorithm edition. Pin input context and editions at entry; retry cannot substitute current reference data.

# Resource safety

Use safe Rust and enforce these resource rules: use checked spans and bounded transformations; do not expose sensitive text in diagnostics. Cancellation and exhaustion may not alter a canonical record.

# Errors

Return `InvalidEncoding`, `InvalidSpan`, `UnsupportedRule`, `BudgetExceeded` as applicable; no fallback fabricates an authorized or verified value.

# Serialization

Version the relevant boundary fields `sourceTextRef`, `rangeUnit`, `span`, `datasetEdition`, `algorithmEdition`, `derivedView`. Exact quantities use a lossless representation. Preserve original source references and unknown statuses without leaking restricted data through diagnostics.

# Testing

File-specific proposed acceptance (NotRun): Two inert presentation summaries contain different declared change references for the same original E1. Keep source reference unchanged and each detached proposal separately versioned.

Case trace: [i2](../../ACCEPTANCE-148.md#i2).

Apply [I2](../../ACCEPTANCE-148.md#i2) once implemented. Assert sanitisation contract behaviour against its fixture including the applicable typed failure. Current result: **NotRun**.
