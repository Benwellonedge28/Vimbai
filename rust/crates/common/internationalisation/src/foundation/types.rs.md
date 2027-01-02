## As built, 2026-12-28

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

`Figure`: an exact number as text, such as `-1234.500`, with every digit kept. It is the only kind of number the crate takes or gives.

| Rule | Where it is tested |
| --- | --- |
| A twenty-one digit amount keeps every digit | `a_twenty_one_digit_amount_keeps_every_digit_in_two_languages_and_reads_back_the_same` in `tests/financial_presentation/large_amounts.rs` |

<!-- Internationalisation types contract; planned design only, no implementation claimed. -->

# Ownership

This file owns **types** for `internationalisation/foundation`. Planned target `src/foundation/types.rs` appears in the pinned design at source line 493; no existing source is replaced.

# Does not own

This file does not own canonical Money, currency or unit definitions, jurisdiction, authentication, business records or posting; no policy approval, external dispatch, physical control, or financial effect.

# Invariants

Publish explicit presentation contracts and typed status, pinned locale and dataset capabilities; integration never changes authoritative quantities or identity. Carry types as a typed element of the foundation boundary; distinguish absent data, explicit values and failed qualification.

# Integration

~~~text
typed application data and explicit locale request
   ↓
Internationalisation types contract
   ↓
presentation and review clients
~~~

# Scalability

No semantic limit is imposed on valid types inputs. Bound memory, CPU and I/O under selected resource policy and preserve explicit progress for multi-item requests.

# Determinism

Order by exact typed input and locale snapshot. Pin input context and editions at entry; retry cannot substitute current reference data.

# Resource safety

Use safe Rust and enforce these resource rules: no provider access beyond declared capability and no writing business records. Cancellation and exhaustion may not alter a canonical record.

# Errors

Return `UnsupportedCapability`, `InvalidContext`, `BudgetExceeded` as applicable; no fallback fabricates an authorized or verified value.

# Serialization

Version the relevant boundary fields `requestId`, `localeRef`, `datasetEdition`, `capability`, `result`. Exact quantities use a lossless representation. Preserve original source references and unknown statuses without leaking restricted data through diagnostics.

# Testing

**Proposed; NotRun.** **Public boundary (NotRun).** Two display profiles leave original Money bytes and posted/accounting states unchanged. Verify the types result tracks its own scoped evidence; an unavailable owner result stays unresolved.
