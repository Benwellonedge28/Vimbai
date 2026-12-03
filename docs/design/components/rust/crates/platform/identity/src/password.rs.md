# password.rs — implementation specification

Source blob `1e5950053d5bb80a727d471fb4922a3591364a07`.

## Authority and integration
Pinned commit `0801fdb6807c99f985a6a8ace878cf9de42345c6`. Proposed contract; D2 candidate, target D4. Inherits security, resilience, sovereignty and coverage mandates. No network, global mutable state or central service dependency. Safe Rust, forbid unsafe in owned code. Operational budgets are deployment policy, not business ceilings. No financial posting authority.

## Ownership and proposed interfaces
Own password validation and versioned verifier; caller owns authorization, account persistence, rate limiting and session revocation. `PasswordPolicy { min_chars: usize, max_input_bytes: usize, max_normalized_bytes: usize, algorithm: HashProfile, corpus_revision: String }`; `HashProfile::Argon2id { memory_kib: u32, iterations: u32, lanes: u32 }`; legacy bcrypt verify-only. `CredentialRecord { encoded_hash: String, normalization: NormalizationVersion, revision: u64 }`. `NormalizationVersion` distinguishes raw legacy, NFKC legacy and NFC new. `verify(password: &str, record: &CredentialRecord, policy: &PasswordPolicy, budget: &HashBudget) -> Result<VerifyOutcome, PasswordError>`; outcomes mismatch, matched, matched-needs-upgrade. Errors distinguish malformed record, unsupported algorithm, policy violation, entropy unavailable, resource exhausted, provider failure. Public login response remains generic. Proposed new Argon2id dependency requires review; no custom KDF.
## Algorithms and lifecycle
New credentials: validate input budget before normalization, normalize NFC, check normalized budget and character count, compare whole candidate against local signed/versioned blocklist including context-specific candidates; no composition rules or routine expiry. Proposed minimum 15 characters for password-only, 8 when always used with MFA; permit at least 64 characters within configured byte budget. Use calibrated Argon2id parameters with reviewed security floors and maximum verification resource budget; never lower parameters silently. Generate independent random salt via approved OS entropy adapter; failure aborts. Store PHC encoding and normalization version, never plaintext. Parse and validate encoded parameters before expensive computation. Legacy bcrypt uses 72-byte algorithm boundary, never truncate. For records without normalization metadata preserve existing normalized-first then raw fallback under bounded work; on successful verification upgrade using revision compare-and-swap, preserving original until durable commit. Explicit reset required if legacy semantics cannot be preserved safely. Do not rehash on mismatch. Distinguish hash generation failure from length failure. Caller must enforce per-account and deployment work admission, generic failure and comparable unknown-account work, and revoke sessions on authorized reset. Rehash failure must not silently corrupt old record; report protected diagnostic and retry under policy.
## Resilience and privacy
Offline corpus updates optional and authenticated; unavailable mandatory corpus prevents new password enrollment, not existing verification. No password or hash in logs, audit or network telemetry. Minimize secret copies and use reviewed zeroization where supported; do not promise compiler-wide erasure. Bound concurrent KDF memory per deployment and isolate tenants. Restore credential records with version metadata; revocation state must not regress on restore.
## Acceptance
1. Password-only policy rejects 14 characters, accepts eligible 15; MFA profile tests 8.
2. Eligible 64-character Unicode passphrase accepted under modern profile.
3. Legacy 73-byte input never truncated; old valid bcrypt verifies.
4. NFC equivalent input verifies new record; legacy NFKC compatibility tested separately.
5. Unknown algorithm or excessive stored work parameters rejected before KDF.
6. Entropy failure creates no credential; resource exhaustion distinct internally.
7. Concurrent reset defeats stale rehash CAS; crash leaves valid old or new record.
8. Blocklist revision and offline behavior tested; no plaintext leaves boundary.
9. Wrong password never upgrades record; public errors do not reveal account existence.
10. Fuzz PHC parsing and normalization; load test tenant work isolation.
## D4 blockers
Inspect accounts, recovery, session and persistence; approve Argon2id/zeroization dependencies, entropy interface, parameter calibration and migration schema. No tests executed.
