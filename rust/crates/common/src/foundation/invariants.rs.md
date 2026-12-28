# foundation/invariants.rs

## As built, 2026-12-26

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

The caller names every condition first, then records what each check found.

| Rule | Where it is tested |
| --- | --- |
| One condition that fails, or that nobody checked, refuses the value | `one_condition_that_fails_or_was_not_checked_is_enough_to_refuse` |
| A failure is reported before a condition that could not be checked | `a_failure_is_reported_even_when_another_condition_is_unchecked` |
| A failure cannot be recorded away afterwards | `a_failure_cannot_be_recorded_away` |
| Requiring nothing, or the same condition twice, is refused | `requiring_nothing_or_the_same_thing_twice_is_refused` |

<!-- Common invariants contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the planned `src/foundation/invariants.rs` responsibility in the Common design. Capture exactness, typed scope, deterministic policy context and failure boundaries that common primitives must retain. No Rust implementation exists at the planned path at the baseline.

# Does not own

This file does not own postings, business formulas, regulatory policy, access control, persistence or provider selection. It owns no new cryptographic algorithms; no command execution outside the owning service, security authority, or financial effect.

# Invariants

Capture exactness, typed scope, deterministic policy context and failure boundaries that common primitives must retain. Validate applicable `SemanticVersion, TypeTag, CapabilityRef, CompatibilityMode` against caller-declared units and policy before producing a value. Keep exact, approximate and compatibility outcomes distinct. Do not replace a safe compatibility entry point without parity.

# Integration

~~~text
Approved typed semantics and context
   ↓
Common invariants contract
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

**Proposed; NotRun.** **Foundation / NotRun.** Two caller roles request identical admitted primitive input and context. Their output and error must be identical; role-specific policy belongs outside Common. Verify the invariants result tracks its own scoped evidence; an unavailable owner result stays unresolved.
