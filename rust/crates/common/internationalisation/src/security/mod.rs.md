## As built, 2026-12-28

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

There is no Rust file for this page. Not built yet: look-alike letters and hidden direction marks wait for the Unicode choice.

# Ownership

This file owns **security public surface** for `internationalisation/security`. Planned target `src/security/mod.rs` appears in the [pinned design](../../INTERNATIONALISATION-DESIGN.md) at source line 1985; no existing source is replaced.

Exact repository placement verified against [pinned master](../../INTERNATIONALISATION-DESIGN.md) line 1985 for `rust/crates/common/internationalisation/src/security/mod.rs`. Planned design only, not implementation evidence.

# Does not own

This file does not own canonical Money, currency or unit definitions, jurisdiction, authentication, business records or posting.

# Invariants

Expose bounded diagnostic evidence about text handling without silently altering protected values or treating display equality as authorization. Export the declared local interfaces: `bidi_controls.rs`, `confusables.rs`, `expansion_budget.rs`, `identifier_diagnostics.rs`, `invisible_characters.rs`, `malformed_patterns.rs`, `mixed_scripts.rs`, `recursion_budget.rs`, `sanitisation_contract.rs`, `suspicious_numbers.rs`, `text_risk.rs`, `validation.rs`. Imports are inert.

Reconciliation rule: Expose exactly the direct owner interfaces text_risk.rs, confusables.rs, mixed_scripts.rs, invisible_characters.rs, bidi_controls.rs, identifier_diagnostics.rs, suspicious_numbers.rs, malformed_patterns.rs, expansion_budget.rs, recursion_budget.rs, sanitisation_contract.rs, validation.rs; catalogue closure neither grants access nor proves runtime qualification, completion or execution.

Exact direct planned child contracts: `bidi_controls.rs.md`, `confusables.rs.md`, `expansion_budget.rs.md`, `identifier_diagnostics.rs.md`, `invisible_characters.rs.md`, `malformed_patterns.rs.md`, `mixed_scripts.rs.md`, `recursion_budget.rs.md`, `sanitisation_contract.rs.md`, `suspicious_numbers.rs.md`, `text_risk.rs.md`, `validation.rs.md`.

# Integration

```text
original text and a qualified profile
   ↓
security public surface
   ↓
presentation, search and accessibility views
```

Accept qualified input and return a versioned result or typed issue. Link source evidence without turning a successful lookup into a business decision.

# Scalability

No semantic limit is imposed on valid security public surface inputs. Bound memory, CPU and I/O under selected resource policy and preserve explicit progress for multi-item requests.

# Determinism

Order by original scalar sequence, explicit span unit and algorithm edition. Pin input context and editions at entry; retry cannot substitute current reference data.

# Resource safety

Use safe Rust and enforce these resource rules: use checked spans and bounded transformations; do not expose sensitive text in diagnostics. Cancellation and exhaustion may not alter a canonical record.

# Errors

Return `InvalidEncoding`, `InvalidSpan`, `UnsupportedRule`, `BudgetExceeded` as applicable; no fallback fabricates an authorized or verified value.

# Serialization

Version the relevant boundary fields `sourceTextRef`, `rangeUnit`, `span`, `datasetEdition`, `algorithmEdition`, `derivedView`. Exact quantities use a lossless representation. Preserve original source references and unknown statuses without leaking restricted data through diagnostics.

# Testing

File-specific proposed acceptance (NotRun): Compare an inert interface manifest for src/security against its 12 declared direct children; omitting validation.rs leaves interface closure incomplete. Restoring that descriptor establishes metadata closure only, no actual operation.

Case trace: [i2](../../ACCEPTANCE-148.md#i2).

Apply [I2](../../ACCEPTANCE-148.md#i2) once implemented. Assert security public surface behaviour against its fixture including the applicable typed failure. Current result: **NotRun**.
