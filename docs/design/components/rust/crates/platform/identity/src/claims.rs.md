# claims.rs — implementation specification

Source blob `c0f58670583816fc347bc4f043481436e6b6b823`.

Pinned commit `0801fdb6807c99f985a6a8ace878cf9de42345c6`. Proposed D2 specification, target D4; not frozen. Inherits security, resilience, sovereignty and coverage mandates. Owned Rust code forbids unsafe. No central runtime dependency or financial posting authority. All budgets are trusted deployment policy, never request-controlled.

## Ownership and interface
Own semantic validation of cryptographically verified claims and mapping to local principal candidates. Do not own RBAC grants, KYC, session issuance or key retrieval. Existing ClaimsPolicy and Identity are compatibility projections, not proof. Proposed `map_verified(token: VerifiedJwt, policy: &ValidatedClaimsPolicy, context: &LoginContext) -> Result<VerifiedIdentity, SsoError>`; `ExternalSubject { provider_id: ProviderId, issuer: String, subject: String }`; opaque VerifiedIdentity binds local principal, organisation, provider revision, authentication evidence and expiry. LoginContext carries trusted time, intended client, nonce challenge and trust scope. Canonical IDs and session transaction interface pending audit. Remove public `map_claims(&ParsedJwt, ...)` from enforcement path; never accept caller-constructed Identity as proof.
## Validation algorithm
Validate policy before activation: nonempty exact issuer/client identifiers, nonnegative bounded leeway, token age/lifetime policy, explicit role mappings. Require exact issuer equality (no trailing slash normalization); nonempty subject and correctly typed audience list. Require intended client audience and authorized-party validation for multi-audience ID tokens. Require exp and iat for OIDC ID token profile; optional nbf must be valid when present. Parse NumericDate as exact integral seconds under this profile; reject strings, fractional values and out-of-range numbers, not silently treat malformed optional claims as absent. Convert to microseconds using checked arithmetic; reject at now >= exp + leeway; reject nbf or iat beyond now + leeway; enforce maximum age and lifetime, exp after iat. Require nonce for initiated login, bind to provider/client/organisation and consume atomically with session issuance; no replay on concurrent requests. Validate token purpose to prevent access-token substitution. External identity key is provider/issuer/subject, not email; no automatic account linking by email. Require boolean email_verified where configured; normalize and validate domains using approved policy; never treat email verification as financial identity verification. Map only explicitly configured group and direct-role claims to local role identifiers scoped to organisation; unknown roles ignored and audited, never promoted. Reject malformed security claims; optional display attributes may be discarded with diagnostic. Locale and timezone are presentation hints, never jurisdiction authority. Return candidate identity only after all checks; local account status, revocation and RBAC/ABAC still required before execution.
## Recovery and migration
Use local provider policy and cached valid trust evidence for supported offline authentication; external login unavailable when required evidence cannot be obtained. Local authentication remains independent. Migrate existing issuer aliases through explicit administrator-approved provider mapping, not implicit normalization. Detect subject collisions before linking; quarantine ambiguous accounts. Preserve old role mapping evidence and require explicit approval of previously unmapped direct roles. Do not log raw claims, email or nonce. Audit stable codes and protected correlation identifiers.
## Acceptance tests
1. Unsigned parsed token cannot reach verified mapping API.
2. Issuer differing only by trailing slash rejected unless separately configured provider.
3. Wrong audience or authorized party rejected.
4. Exact expiration boundary rejects; checked overflow returns error.
5. Malformed optional nbf/iat cannot bypass checks.
6. Concurrent nonce reuse yields at most one session.
7. Same subject from distinct issuers does not merge accounts.
8. Unmapped external admin role grants nothing.
9. String email_verified rejected in strict profile.
10. Locale/timezone cannot change accounting jurisdiction or authorization.
## D4 blockers
Inspect session.rs, store.rs, idp.rs, accounts.rs, canonical identity types and runtime middleware. Reconcile nonce transaction, time/error types and all public callers. Tests not executed.
