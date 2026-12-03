# src/hash.rs — implementation contract

Status: D2 candidate; unclaimed local design, not frozen.
Source: `rust/crates/common/src/hash.rs`; commit `0801fdb6807c99f985a6a8ace878cf9de42345c6`; blob `d594ca880ce8314235789b428afc40426067b420`. Complete source inspected. Proposed interfaces below are not existing APIs.

## Authority and existing behavior
Own byte-digest primitives only. Existing sha256_hex calls state_for, copies input, pads it and multiplies length by eight unchecked. Existing vectors cover empty, abc, 56-byte and 1000-byte messages. SHA-256 constants and block sizes are protocol requirements, not arbitrary resource ceilings. Identity and integrity consumers are named in source comments; actual call sites remain to be reconciled.

## Proposed contract
DigestAlgorithm, DigestValue (algorithm and bytes), DigestError {Unsupported, LengthOverflow, BudgetExceeded, InputFailure}, DigestContext with update(&[u8]) -> Result<(), DigestError> and consuming finalize() -> Result<DigestValue, DigestError>. Prefer reviewed streaming Safe Rust implementation after dependency review; retain sha256_hex compatibility for verified legacy callers. Maintain checked total byte count; reject before exceeding algorithm length encoding. Process complete blocks incrementally and retain only partial block; finalize once with standard padding. Canonical hex lowercase, fixed algorithm-defined length. Never hash ambiguous concatenations: structured evidence uses versioned domain tag and length-prefixed fields; canonical serialization owned by evidence contract, not hash module. Raw legacy digests remain verifiable byte-for-byte. No silent algorithm substitution.

## Security, resilience and integration
Unkeyed digest is not authentication, password storage or entropy. Delegate MAC, signatures, key management and password derivation to security authorities. No raw sensitive input in diagnostics. Per-operation byte/work budgets and cancellation at stream boundaries; no partial digest accepted as final evidence. Offline deterministic; no network or global mutable state. Restore verification checks trusted manifest/signature separately. Migration inventory records algorithm, canonicalization and version; dual verification only under explicit migration policy. Safe Rust, no new dependency until workspace audit. D4 requires consumer review and conformance evidence.

## Acceptance criteria
1. Existing four vectors match exactly.
2. Every split of a test message yields same digest as one-shot.
3. Boundary lengths 55,56,63,64,65 match independent reference.
4. Large streamed input has bounded working memory.
5. Length overflow fails before state mutation.
6. Unsupported algorithms fail explicitly.
7. Domain-separated structured inputs cannot collide by concatenation ambiguity.
8. Interrupted stream cannot publish a completed digest.
9. Legacy stored digests remain verifiable.
10. Security consumers cannot treat raw digest as verified authentication evidence.
