# Cryptographic interoperability fixtures
Source: rust/crates/platform/identity/src/fixtures.rs; blob e8760e88e57afaf25c1569a8b4335cb1f2c50c87; fully inspected.

Status: D2 candidate; target D4. Local unclaimed design draft. Source commit 0801fdb6807c99f985a6a8ace878cf9de42345c6. Authority: identity crate DESIGN.md and integration-audit.md; production behavior is owned by the corresponding implementation contracts, not fixtures. Safe Rust first-party tests. No tests executed in this batch.
## Ownership and interfaces
Test-only module owns immutable external signature vectors, not runtime keys. Preserve NOW_MICROS, RSA_JWK_JSON, EC_JWK_JSON, RS256_JWT, ES256_JWT, HS256_JWT, HS256_TEST_SECRET, EXPIRED_JWT, WRONG_AUDIENCE_JWT, WRONG_ISSUER_JWT, SAML_ASSERTION_XML and SAML_SIGNATURE_B64. Consumers: tests.rs; production builds must not expose fixtures. Existing comments identify Python cryptography/OpenSSL but do not establish exact generator versions or reproducibility. Detached SAML vector is not XMLDSig evidence.
## Proposed fixture manifest
Each vector records id, protocol, algorithm, expected outcome, exact input digest, public-key digest, clock, policy revision, generator name/version and provenance. Use test-only synthetic identities and keys. Record missing historical provenance as unknown; never invent it. Generation is an explicit offline developer task, not a network-dependent build step. New vectors include independent XMLDSig signer output, duplicate key IDs, invalid signatures, algorithm mismatch, audience and issuer mismatch, temporal boundaries and replay identifiers. Negative vectors must isolate the intended failure; use independently signed malformed claims when testing claims rather than signature rejection.
## Acceptance
1. Existing bytes remain unchanged unless a reviewed migration records both digests.
2. Independent verification reproduces positive results at fixture clock.
3. Each negative vector fails at its declared verification stage.
4. Fixture secrets are synthetic and unavailable in production artifacts.
5. Detached signatures and XMLDSig vectors are classified separately.
6. Manifest digest mismatch blocks conformance.
7. Tests run without network or real credentials.
8. Generator provenance is documented or explicitly unknown.
## Freeze blockers
Generator evidence, standard SAML implementation selection, dependency and consumer verification, test execution.
