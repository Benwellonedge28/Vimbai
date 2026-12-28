# foundation/capabilities.rs

## As built, 2026-12-26

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

| Rule | Where it is tested |
| --- | --- |
| Only what is declared, in that edition, is supported. An exact conversion is never replaced by a rounded one | `an_exact_conversion_is_not_replaced_by_a_rounded_one` |
| Declaring nothing supports nothing | `declaring_nothing_supports_nothing` |
| A set written for another edition of the contract is refused | `a_set_written_for_another_contract_is_refused` |

<!-- Common capabilities contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the planned `src/foundation/capabilities.rs` responsibility in the Common design. Describe supported value domains and exact encoding variants without runtime provider claims or consumer-specific exceptions. No Rust implementation exists at the planned path at the baseline.

# Does not own

This file does not own postings, business formulas, regulatory policy, access control, persistence or provider selection. It owns no new cryptographic algorithms; no command execution outside the owning service, security authority, or financial effect.

# Invariants

Describe supported value domains and exact encoding variants without runtime provider claims or consumer-specific exceptions. Validate applicable `SemanticVersion, TypeTag, CapabilityRef, CompatibilityMode` against caller-declared units and policy before producing a value. Keep exact, approximate and compatibility outcomes distinct. Do not replace a safe compatibility entry point without parity.

# Integration

~~~text
Approved typed semantics and context
   ↓
Common capabilities contract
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

**Proposed; NotRun.** **Foundation / NotRun.** Two caller roles request identical admitted primitive input and context. Their output and error must be identical; role-specific policy belongs outside Common. Verify the capabilities result tracks its own scoped evidence; an unavailable owner result stays unresolved.
