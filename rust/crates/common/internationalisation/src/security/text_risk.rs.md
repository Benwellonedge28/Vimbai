## As built, 2026-12-28

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

There is no Rust file for this page. Not built yet: look-alike letters and hidden direction marks wait for the Unicode choice.

# Ownership

This file owns **text risk** for `internationalisation/security`. Planned target `src/security/text_risk.rs` appears in the [pinned design](../../INTERNATIONALISATION-DESIGN.md) at source line 1986; no existing source is replaced.

Exact repository placement verified against [pinned master](../../INTERNATIONALISATION-DESIGN.md) line 1986 for `rust/crates/common/internationalisation/src/security/text_risk.rs`. Planned design only, not implementation evidence.

# Does not own

This file does not own canonical Money, currency or unit definitions, jurisdiction, authentication, business records or posting.

# Invariants

Expose bounded diagnostic evidence about text handling without silently altering protected values or treating display equality as authorization. Carry text risk as a typed element of the security boundary; distinguish absent data, explicit values and failed qualification.

Reconciliation rule: Text diagnostic summary records per-observation type and profile edition without synthesizing an authorization or one global risk verdict from display labels.

# Integration

```text
original text and a qualified profile
   ↓
text risk
   ↓
presentation, search and accessibility views
```

Accept qualified input and return a versioned result or typed issue. Link source evidence without turning a successful lookup into a business decision.

# Scalability

No semantic limit is imposed on valid text risk inputs. Bound memory, CPU and I/O under selected resource policy and preserve explicit progress for multi-item requests.

# Determinism

Order by original scalar sequence, explicit span unit and algorithm edition. Pin input context and editions at entry; retry cannot substitute current reference data.

# Resource safety

Use safe Rust and enforce these resource rules: use checked spans and bounded transformations; do not expose sensitive text in diagnostics. Cancellation and exhaustion may not alter a canonical record.

# Errors

Return `InvalidEncoding`, `InvalidSpan`, `UnsupportedRule`, `BudgetExceeded` as applicable; no fallback fabricates an authorized or verified value.

# Serialization

Version the relevant boundary fields `sourceTextRef`, `rangeUnit`, `span`, `datasetEdition`, `algorithmEdition`, `derivedView`. Exact quantities use a lossless representation. Preserve original source references and unknown statuses without leaking restricted data through diagnostics.

# Testing

File-specific proposed acceptance (NotRun): Two inert diagnostics use same category but distinct profile revisions. Preserve their separate references and unresolved status; no identity mutation.

Case trace: [i2](../../ACCEPTANCE-148.md#i2).

Apply [I2](../../ACCEPTANCE-148.md#i2) once implemented. Assert text risk behaviour against its fixture including the applicable typed failure. Current result: **NotRun**.
