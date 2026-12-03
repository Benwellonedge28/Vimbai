# totp.rs — implementation specification

Source blob `87b073c7a403e47b9a1e65a4c59b7510ebb21a43`.

Pinned commit `0801fdb6807c99f985a6a8ace878cf9de42345c6`. Proposed D2 specification, target D4; not frozen. Inherits security, resilience, sovereignty and coverage mandates. Owned Rust code forbids unsafe. No central runtime dependency or financial posting authority. All budgets are trusted deployment policy, never request-controlled.

## Ownership and interface
Own RFC 4226/6238 computation and provisioning serialization, not enrollment persistence, session issuance or authorization. Existing `secret`, `encode_base32`, `decode_base32`, `hotp_value`, `step_at`, `code_at`, `verify_at`, `provisioning_uri` are migration surfaces. Proposed `TotpProfile { algorithm: TotpAlgorithm, digits: u32, period_seconds: NonZeroU64, drift_steps: u64 }`, `TotpAlgorithm { Sha1, Sha256, Sha512 }`, `TotpError { InvalidProfile, InvalidSecret, InvalidCode, EntropyUnavailable, BudgetExceeded, ClockUntrusted, Replay, StoreUnavailable }`. `generate_secret(profile: &ValidatedProfile, entropy: &mut dyn EntropySource) -> Result<SecretBytes, TotpError>`; `matching_steps(secret: &SecretBytes, code: &str, now_seconds: u64, profile: &ValidatedProfile) -> Result<Vec<u64>, TotpError>`. SecretBytes is opaque, redacted, zeroizing; shared entropy and secret types pending crypto authority reconciliation. ValidatedProfile is privately constructed from approved algorithm profiles and checked work budgets.
## Algorithm and invariants
Preserve legacy SHA1/6 digits/30 seconds/20-byte seed as interoperable profile, not a universal business ceiling. New profiles require authenticator compatibility and security review. Generate seed using approved OS entropy; never panic or substitute predictable randomness. Decode imported Base32 only after explicit human-input normalization of whitespace and separators; reject internal padding, invalid lengths, nonzero trailing bits and undersized keys. Canonical provisioning URI percent-encodes every untrusted field, including secret if not already canonical; never logs or caches URI. Validate ASCII code length; compute counter range with checked arithmetic and bounded candidate count before work. Decode seed once, evaluate all candidates using vetted HMAC and constant-time code comparisons; collect matches without early exit. Reject ambiguous matches rather than allowing replay via another matching counter. MFA store must atomically compare and advance per-enrollment last accepted counter and consume challenge; issue session only after durable success. Reject counters at or below watermark, including after restart. Clock rollback does not reset watermark. Independent offline replicas cannot share one enrollment without coordinated consumption; use device-specific enrollment or deny during partition. Rate limit attempts by account and trust domain; no secret or code in audit. Provisioning requires authenticated re-enrollment and confirmation; revoke old seed atomically after confirmation.
## Recovery and migration
Keep existing enrolled profiles and seed interpretation only through validated migration; quarantine malformed seeds, offer authenticated recovery. Do not silently weaken MFA when entropy, storage or clock unavailable. Preserve encrypted replay watermark in backups; restore with revocation/re-enrollment if rollback cannot be ruled out. Existing mfa.rs callers must be audited before replacing legacy functions.
## Acceptance tests
1. RFC 6238 SHA1 vectors match existing tests; new profiles pass their own published vectors.
2. Inject entropy failure: typed error, no enrollment or session.
3. Invalid Base32 padding and trailing bits rejected; valid human formatting canonicalizes.
4. Drift beyond configured budget rejected before HMAC work.
5. Concurrent reuse of one code yields at most one durable success.
6. Restart and clock rollback cannot reuse consumed counter.
7. Ambiguous counter matches fail closed.
8. Provisioning URI escapes reserved characters and is absent from logs.
9. Partitioned replica cannot independently consume shared enrollment.
10. Existing valid SHA1 enrollment continues after migration.
## D4 blockers
Inspect mfa.rs, session/store transaction interfaces, clock trust and secret storage; approve algorithm registry and exact shared types. Tests specified, not executed.
