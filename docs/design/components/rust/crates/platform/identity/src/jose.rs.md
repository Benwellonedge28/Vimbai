# jose.rs — implementation specification

Source blob `ee2298f11fb25eb60bf649dc46dd7f342d2236ae`.

Pinned commit `0801fdb6807c99f985a6a8ace878cf9de42345c6`. Proposed D2 specification, target D4; not frozen. Inherits security, resilience, sovereignty and coverage mandates. Owned Rust code forbids unsafe. No central runtime dependency or financial posting authority. All budgets are trusted deployment policy, never request-controlled.

## Ownership and interface
Own compact JWS parsing, key eligibility and signature verification; not issuer claim mapping or HTTP discovery. Preserve existing Alg/AlgPolicy/Jwk/Jwks compatibility through adapters. Proposed `ParsedJwt` has private fields and is explicitly untrusted; `VerifiedJwt` is opaque, constructible only by successful verification, binds issuer configuration revision, key fingerprint and algorithm. `parse(token: &str, budget: &JoseBudget) -> Result<ParsedJwt, SsoError>`; `verify(parsed: ParsedJwt, keys: &TrustedKeySet, policy: &ValidatedAlgPolicy) -> Result<VerifiedJwt, SsoError>`. TrustedKeySet comes only from configured provider authority, not token headers. JoseBudget includes input bytes, JSON depth, key count, decoded key bytes and verification work; checked allocation, no partial acceptance. Shared error catalogue and key fingerprint type pending reconciliation.
## Verification algorithm
Require exactly three nonempty compact segments; strict URL_SAFE_NO_PAD decode, reject duplicate JSON members recursively, non-object header/payload, unsupported critical headers and unsupported detached/unencoded payload modes. Preserve original signing bytes. Require supported algorithm explicitly allowed by validated provider policy; reject none and algorithm confusion. Select eligible key by exact kid, key type, algorithm, signature use and key_ops verify; absent kid requires exactly one eligible key. Reject duplicate eligible kid rather than selecting first. Never resolve token-supplied jku/x5u or embedded keys. Validate RSA modulus/exponent against approved security and resource policy before big integer work; validate EC coordinates exactly 32 bytes for P-256 before conversion; reject invalid point/signature length. HMAC only for explicitly trusted first-party symmetric providers with adequate key entropy/length and matching algorithm metadata; never ingest symmetric secrets from public JWKS. Verify using vetted libraries, PSS salt length equal to hash length, constant-time MAC comparison. No fallback algorithm. Return opaque verified token only after success; redact Debug for all token/key material, do not serialize proof as a reusable authorization grant.
## Resilience and migration
Unknown key may trigger one policy-bounded refresh through configured discovery authority, coalesced per provider; retry only with validated snapshot. Offline verification uses nonexpired trusted key snapshot and local revocation policy; stale or unavailable required evidence denies. Keep previous valid snapshot on failed refresh, never silently extend expiry. Migrate callers of verify_token and verify_with_key to VerifiedJwt; remove public unverified mapping path after consumer audit. Reject malformed input without panic, isolate expensive verification per tenant. Existing supported algorithms remain available subject to validated policy; unsupported algorithms remain explicit errors.
## Acceptance tests
1. Valid existing RS/PS/ES and authorized HS fixtures verify.
2. None and RSA/HMAC confusion rejected.
3. Duplicate kid and ambiguous missing kid rejected.
4. Invalid EC coordinate lengths return error without panic.
5. Duplicate claims/header members and unknown critical headers rejected.
6. Untrusted key URL cannot cause network access.
7. Wrong use/key_ops/algorithm and weak key rejected.
8. Oversized input rejected before expensive allocation or crypto.
9. Debug output contains no token or symmetric key.
10. Unverified ParsedJwt cannot construct VerifiedJwt through public API (compile-fail test).
## D4 blockers
Inspect discovery.rs, idp.rs, store.rs, fixtures and all consumers; reconcile cryptographic provider policy, key lifecycle, exact error variants and dependency versions. Tests not executed.
