# cryptography/mod.rs

## As built, 2026-12-26

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

Declares `digest` and `hashing`. No keys, passwords or signatures are handled here. `src/hash.rs` uses it.

# Ownership

This file owns the planned `src/cryptography/mod.rs` responsibility in the [Common design](../../COMMON-DESIGN.md). Expose only established defensive primitives and qualified verification results. No keys, credentials, protocol or policy defaults are owned here.

No Rust implementation exists at the planned path at the baseline.

[hash.rs](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/common/src/hash.rs) supplies the current SHA-256 hex facade and public-vector tests. Keep standard interoperable output and use established approved providers for new ports, without changing the cryptographic algorithm.

Exact repository placement verified against [pinned master](../../COMMON-DESIGN.md) line 364 for `rust/crates/common/src/cryptography/mod.rs`. Planned design only, not implementation evidence.

# Does not own

This file does not own postings, business formulas, regulatory policy, access control, persistence or provider selection. It owns no new cryptographic algorithms.

# Invariants

Expose only established defensive primitives and qualified verification results. No keys, credentials, protocol or policy defaults are owned here. Validate applicable `AlgorithmId, ByteStreamIdentity, Digest, VerificationOutcome` against caller-declared units and policy before producing a value. Keep exact, approximate and compatibility outcomes distinct. Do not replace a safe compatibility entry point without parity.

Reconciliation rule: Expose exactly the direct owner interfaces digest/mod.rs, hashing/mod.rs; catalogue closure neither grants access nor proves runtime qualification, completion or execution.

Exact direct planned child contracts: `digest/mod.rs.md`, `hashing/mod.rs.md`.

# Integration

```text
Admitted bytes and approved digest provider
   ↓
Common cryptography/mod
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

File-specific proposed acceptance (NotRun): Compare an inert interface manifest for src/cryptography against its 2 declared direct children; omitting hashing/mod.rs leaves interface closure incomplete. Restoring that descriptor establishes metadata closure only, no actual operation.

Case trace: [cm111-03](../../COMMON-PRIMITIVES-ACCEPTANCE-111.md#cm111-03).

Run [CM111-03](../../COMMON-PRIMITIVES-ACCEPTANCE-111.md#cm111-03) with focused positive/negative cases on the file rule: Expose only established defensive primitives and qualified verification results. No keys, credentials, protocol or policy defaults are owned here. Validate invariance on readback and compatibility. New behavior remains NotRun.
