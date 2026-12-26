# foundation/semantics.rs

## As built, 2026-12-26

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

| Rule | Where it is tested |
| --- | --- |
| Only the very edition required is accepted, not a newer or older one | `neither_a_newer_nor_an_older_edition_is_taken_for_the_one_required` |
| Editions count from 1 | `there_is_no_edition_zero_even_when_read_from_a_file` |

<!-- Common semantics contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the planned `src/foundation/semantics.rs` responsibility in the Common design. Version canonical equivalence and type/unit comparison rules; no display representation changes business meaning. No Rust implementation exists at the planned path at the baseline.

# Does not own

This file does not own postings, business formulas, regulatory policy, access control, persistence or provider selection. It owns no new cryptographic algorithms; no command execution outside the owning service, security authority, or financial effect.

# Invariants

Version canonical equivalence and type/unit comparison rules; no display representation changes business meaning. Validate applicable `SemanticVersion, TypeTag, CapabilityRef, CompatibilityMode` against caller-declared units and policy before producing a value. Keep exact, approximate and compatibility outcomes distinct. Do not replace a safe compatibility entry point without parity.

# Integration

~~~text
Approved typed semantics and context
   ↓
Common semantics contract
   ↓
Common value contracts for any consumer
~~~

# Scalability

No semantic limit is imposed on admitted mathematical magnitude or total history. Enforce configured digit, byte and work limits at boundaries and report exhaustion ahead of expensive allocation or precision loss.

# Determinism

For identical admitted representation and context return identical logical value or typed failure. Stable ties use the declared ordering, and system clocks, locale and output formatting cannot alter exact primitive semantics.

# Resource safety

Use safe Rust and established libraries. Reject hazardous input sizes before construction, separate approximation/error metadata, and support bounded streaming when applicable.

# Errors

Distinguish `UnsupportedSemanticVersion or IncompatibleType` and disallowed implicit defaults. Return sanitized field or type context; failed validation never becomes a numeric zero, empty scope or exact financial value.

# Serialization

Version applicable `SemanticVersion, TypeTag, CapabilityRef, CompatibilityMode` and preserve explicit unit, original precision metadata and exact canonical representation. Keep absent, null and zero distinct at the qualified boundary; document compatibility conversion explicitly.

# Testing

**Proposed; NotRun.** **Foundation / NotRun.** Two caller roles request identical admitted primitive input and context. Their output and error must be identical; role-specific policy belongs outside Common. Verify the semantics result tracks its own scoped evidence; an unavailable owner result stays unresolved.
