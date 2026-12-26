# validation/text.rs

## As built, 2026-12-26

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

| Rule | Where it is tested |
| --- | --- |
| Text is kept exactly as given, or refused | `text_is_kept_as_it_is_or_refused` |
| Line breaks need permission, and other control characters never get it | `line_breaks_need_permission_and_other_control_characters_never_get_it` |

<!-- Common text contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the planned `src/validation/text.rs` responsibility in the Common design. Validate declared encoding, normalization and length policy while preserving exact input/protected content boundaries. No Rust implementation exists at the planned path at the baseline.

# Does not own

This file does not own postings, business formulas, regulatory policy, access control, persistence or provider selection. It owns no new cryptographic algorithms; no command execution outside the owning service, security authority, or financial effect.

# Invariants

Validate declared encoding, normalization and length policy while preserving exact input/protected content boundaries. Validate applicable `TypeTag, Presence, ConfiguredBudget, ValidationResult` against caller-declared units and policy before producing a value. Keep exact, approximate and compatibility outcomes distinct. Do not replace a safe compatibility entry point without parity.

# Integration

~~~text
External values and approved constraints
   ↓
Common text contract
   ↓
Exact admitted value or safe diagnostic
~~~

# Scalability

No semantic limit is imposed on admitted mathematical magnitude or total history. Enforce configured digit, byte and work limits at boundaries and report exhaustion ahead of expensive allocation or precision loss.

# Determinism

For identical admitted representation and context return identical logical value or typed failure. Stable ties use the declared ordering, and system clocks, locale and output formatting cannot alter exact primitive semantics.

# Resource safety

Use safe Rust and established libraries. Reject hazardous input sizes before construction, separate approximation/error metadata, and support bounded streaming when applicable.

# Errors

Distinguish `Missing, Invalid or BudgetExceeded` and disallowed implicit defaults. Return sanitized field or type context; failed validation never becomes a numeric zero, empty scope or exact financial value.

# Serialization

Version applicable `TypeTag, Presence, ConfiguredBudget, ValidationResult` and preserve explicit unit, original precision metadata and exact canonical representation. Keep absent, null and zero distinct at the qualified boundary; document compatibility conversion explicitly.

# Testing

**Proposed; NotRun.** **Validation / NotRun.** A blank numeric string, explicit null, zero and digit-budget exhaustion each follow their declared distinct outcome. Configure smaller budget to ensure checks happen before costly construction. Verify the text result tracks its own scoped evidence; an unavailable owner result stays unresolved.
