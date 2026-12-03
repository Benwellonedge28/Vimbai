# crypto.rs — implementation specification

Source blob `71655b782e0dca830abf9aecd9c9e77e646948f6`.

## Authority and integration
Pinned commit `0801fdb6807c99f985a6a8ace878cf9de42345c6`. Proposed contract; D2 candidate, target D4. Inherits security, resilience, sovereignty and coverage mandates. No network, global mutable state or central service dependency. Safe Rust, forbid unsafe in owned code. Operational budgets are deployment policy, not business ceilings. No financial posting authority.

## Ownership and API
Own canonical binary encoding for identity protocols; delegate hashing to `vimbai_common::hash` pending common implementation audit. Do not implement signing, entropy or key storage here. Retain `sha256_hex(&str)->String` for compatibility only; it is not a password KDF or random token generator.
Proposed `decode_jose(input: &str, budget: &DecodeBudget) -> Result<Vec<u8>, DecodeError>`; `DecodeBudget { max_input_bytes: usize, max_output_bytes: usize }`; errors `InvalidAlphabet`, `InvalidLength`, `NonCanonical`, `BudgetExceeded`, `AllocationFailed`. `encode_jose(input: &[u8], budget: &DecodeBudget) -> Result<String, DecodeError>`. Budget supplied by trusted caller. No partial output on failure.
## Algorithm
Reject input above budget before allocating. Accept ASCII A-Z a-z 0-9 hyphen underscore only; reject padding, whitespace, standard base64 symbols. Reject length modulo four equal to one. Compute decoded length using checked arithmetic, reserve fallibly, decode with existing base64 dependency URL_SAFE_NO_PAD configured to reject trailing bits. Verify canonical round trip. Encoding checks output length before allocation. Never normalize signed token bytes before signature verification. Legacy decoder may remain for explicitly identified non-JOSE data only; audit consumers before removal. No fallback from strict verification to permissive parsing.
## Security and recovery
Treat token segments as sensitive; no raw bytes in diagnostics. Invalid input is a typed rejection; exhausted resources are retryable only under authorized budget policy. No entropy fallback; randomness belongs to platform credential issuer. No cache shared across trust domains. Hash identifiers must be purpose-separated by callers; review token derivation before claiming unpredictability.
## Acceptance
1. Empty encoding round trips; protocol layer rejects empty required segments.
2. `Zg` decodes to byte 0x66; `Zh` rejected for nonzero trailing bits.
3. `Zg=`, `+w`, `/w`, whitespace and one-character inputs rejected.
4. Unicode input rejected without panic.
5. Budget exceeded returns typed error without partial output.
6. Arbitrary bytes round trip under budget; fuzz malformed input.
7. SHA-256 known-answer tests match common authority.
8. Signature verification consumes original compact bytes, not re-encoded input (integration test).
## D4 blockers
Audit jose, accounts, common hash, dependency versions and all decoder consumers; confirm shared resource/error types and applicable instructions. No tests executed.
