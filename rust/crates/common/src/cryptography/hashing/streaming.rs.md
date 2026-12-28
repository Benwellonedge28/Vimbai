# cryptography/hashing/streaming.rs

## As built, 2026-12-26

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

The length has to be known beforehand, so that a piece missing at the end is noticed.

| Rule | Where it is tested |
| --- | --- |
| However it is cut, the whole has one digest | `however_it_is_cut_the_whole_has_one_digest` |
| A stream that stops early or runs over has none | `a_stream_that_stops_early_or_runs_over_has_no_digest` |
| Nor has one from a failing disk, or past the budget | `a_failing_disk_and_a_spent_budget_give_no_digest` |

# Ownership

This file owns the planned `src/cryptography/hashing/streaming.rs` responsibility in the [Common design](../../../COMMON-DESIGN.md). Hash the exact admitted bytes in their original order through the approved streaming API; a stopped stream cannot yield qualified full-artifact integrity.

No Rust implementation exists at the planned path at the baseline.

Exact repository placement verified against [pinned master](../../../COMMON-DESIGN.md) line 373 for `rust/crates/common/src/cryptography/hashing/streaming.rs`. Planned design only, not implementation evidence.

# Does not own

This file does not own postings, business formulas, regulatory policy, access control, persistence or provider selection. It owns no new cryptographic algorithms.

# Invariants

Hash the exact admitted bytes in their original order through the approved streaming API; a stopped stream cannot yield qualified full-artifact integrity. Validate applicable `AlgorithmId, ByteStreamIdentity, Digest, VerificationOutcome` against caller-declared units and policy before producing a value. Keep exact, approximate and compatibility outcomes distinct. Do not replace a safe compatibility entry point without parity.

Reconciliation rule: Streaming integrity-result metadata binds original byte-stream reference and declared extent; an incomplete extent cannot be presented as full-artifact proof.

# Integration

```text
Admitted bytes and approved digest provider
   ↓
Common cryptography/hashing/streaming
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

File-specific proposed acceptance (NotRun): Synthetic report extent 3 has only two opaque segment references and partial-status record. Keep incomplete, no completed digest result or real hashing.

Case trace: [cm111-03](../../../COMMON-PRIMITIVES-ACCEPTANCE-111.md#cm111-03).

Run [CM111-03](../../../COMMON-PRIMITIVES-ACCEPTANCE-111.md#cm111-03) with focused positive/negative cases on the file rule: Hash the exact admitted bytes in their original order through the approved streaming API; a stopped stream cannot yield qualified full-artifact integrity. Validate invariance on readback and compatibility. New behavior remains NotRun.
