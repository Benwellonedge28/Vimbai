# Identity integration conformance
Source: rust/crates/platform/identity/src/tests.rs; blob 48092b26fbb4515e11fc7629dab9c4112bdd708f. Inspected first 18,000 of 23,944 characters; remaining portion pending.

Status: D2 candidate; target D4. Local unclaimed design draft. Source commit 0801fdb6807c99f985a6a8ace878cf9de42345c6. Authority: identity crate DESIGN.md and integration-audit.md; production behavior is owned by the corresponding implementation contracts, not fixtures. Safe Rust first-party tests. No tests executed in this batch.
## Ownership
Tests orchestrate claims, discovery, JOSE, SAML, locale, registry, sessions and SsoStore. Existing helpers rsa_jwks, ec_jwks, hmac_jwk, policy, rsa_provider, saml_provider and jwt_request provide deterministic setup. Preserve positive external vectors and stable public codes where safe. Do not preserve insecure direct session access or caller-selected nonce as authority.
## Proposed harness
Test cases contain case ID, fixture ID, policy revision, trusted clock, entropy schedule, initial state, operation, expected result and expected durable state delta. Inject deterministic clock and entropy only through test implementations of production interfaces. Use production transaction adapter contract with both memory and durable backends; memory success is not durable proof. Synchronize competing operations at the read/commit boundary, inject failure before commit and after commit before response, restart and inspect persisted state. No real credentials or network. Resource budgets are explicit test inputs, not universal limits. Fail closed on missing evidence.
## Acceptance matrix
1. RS256 and ES256 independent vectors verify under registered policies.
2. HS256 is accepted only under explicit symmetric trust policy.
3. Tampered, unsigned, unknown-key and ambiguous-key tokens fail.
4. Issuer, audience, purpose and nonce mismatch fail independently.
5. Expiration equality rejects; checked arithmetic handles extreme clocks.
6. Discovery rejects invalid URL structure and unapproved destinations.
7. SAML rejects unsigned consumed nodes and replay; detached legacy is separately classified.
8. Locale fallback honors supported preferences and never changes machine codes.
9. Disabled provider cannot authenticate or validate existing sessions under fallback policy.
10. Concurrent rotation has at most one successful state transition.
11. Cross-organisation session lookup, eviction and revocation cannot affect another scope.
12. Restart preserves revocation and audit evidence; failed commit issues no usable token.
13. Budget exhaustion denies without corrupting another tenant's state.
14. MFA challenge cannot authorize ordinary resource access.
## Freeze blockers
Read remaining tests, resolve nested instructions, inspect runtime consumers and actual transaction adapters, execute conformance on supported backends. No D4 claim.
