# cryptography/hashing/verification.rs

## As built, 2026-12-26

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

| Rule | Where it is tested |
| --- | --- |
| One changed byte is noticed | `one_changed_byte_is_noticed` |

Whoever could change the bytes and the digest together would pass. It is not for comparing secrets.

# Ownership

This file owns the planned `src/cryptography/hashing/verification.rs` responsibility in the [Common design](../../../COMMON-DESIGN.md). Compare stored expected digest to the approved library result over exact reopened bytes; mismatch is explicit and equal digest doesn't prove scope or authorization.

No Rust implementation exists at the planned path at the baseline.

Exact repository placement verified against [pinned master](../../../COMMON-DESIGN.md) line 374 for `rust/crates/common/src/cryptography/hashing/verification.rs`. Planned design only, not implementation evidence.

# Does not own

This file does not own postings, business formulas, regulatory policy, access control, persistence or provider selection. It owns no new cryptographic algorithms.

# Invariants

Compare stored expected digest to the approved library result over exact reopened bytes; mismatch is explicit and equal digest doesn't prove scope or authorization. Validate applicable `AlgorithmId, ByteStreamIdentity, Digest, VerificationOutcome` against caller-declared units and policy before producing a value. Keep exact, approximate and compatibility outcomes distinct. Do not replace a safe compatibility entry point without parity.

Reconciliation rule: Integrity report metadata associates declared expected digest, independent observed result and original artifact coverage; an equal label does not prove scope or authority.

# Integration

```text
Admitted bytes and approved digest provider
   ↓
Common cryptography/hashing/verification
   ↓
Interoperable integrity result
```

No platform or domain crate is required by this primitive. Pass contextual policy explicitly rather than loading it implicitly.

# Scalability

No semantic limit is imposed on admitted mathematical magnitude or total history. Enforce configured digit, byte and work limits at boundaries and report exhaustion ahead of expensive allocation or precision loss.

# Determinism

For identical admitted representation and context return identical logical value or typed failure. Stable ties use the declared ordering, and system clocks, locale and output formatting cannot alter exact primitive semantics.

# Resource safety

Use safe Rust and established libraries. Reject hazardous input sizes before construction, separate approximation/error metadata, and support bounded streaming when applicable.

# Errors

Distinguish `UnsupportedAlgorithm, MalformedDigest or IncompleteStream` and disallowed implicit defaults. Return sanitized field or type context; failed validation never becomes a numeric zero, empty scope or exact financial value.

# Serialization

Version applicable `AlgorithmId, ByteStreamIdentity, Digest, VerificationOutcome` and preserve explicit unit, original precision metadata and exact canonical representation. Keep absent, null and zero distinct at the qualified boundary; document compatibility conversion explicitly.

# Testing

File-specific proposed acceptance (NotRun): Two inert report descriptors carry the same digest label, but one lacks complete artifact coverage reference. Keep qualified-reference versus unverified/unknown status separately; no cryptographic calculation.

Case trace: [cm111-03](../../../COMMON-PRIMITIVES-ACCEPTANCE-111.md#cm111-03).

Run [CM111-03](../../../COMMON-PRIMITIVES-ACCEPTANCE-111.md#cm111-03) with focused positive/negative cases on the file rule: Compare stored expected digest to the approved library result over exact reopened bytes; mismatch is explicit and equal digest doesn't prove scope or authorization. Validate invariance on readback and compatibility. New behavior remains NotRun.
