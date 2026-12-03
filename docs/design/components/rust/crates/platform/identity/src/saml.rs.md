# saml.rs — implementation contract

Status: D2 candidate; target D4. Unclaimed local draft.

Source: `rust/crates/platform/identity/src/saml.rs` at `0801fdb6807c99f985a6a8ace878cf9de42345c6`, blob `b31ca2fe4f088f3238b66109ce44e0bac01a19c8`. Full source inspected. Authority: root design, identity and zero-trust contracts, coverage readiness gates. Safe Rust 2021; no arbitrary business ceilings.

## Ownership and interface
Own SAML protocol parsing and verification, not provider registration, session issuance or role assignment. Existing `parse_assertion`, `AssertionPolicy::check`, `verify_signature` are not a sufficient standard SAML authentication boundary. Proposed `verify_response(raw: &[u8], provider: &ProviderSnapshot, request: &PendingLogin, now: TrustedInstant, budget: &SamlBudget) -> Result<VerifiedSamlIdentity, SsoError>`; opaque output binds verified assertion ID, issuer, subject, audience, request ID, recipient, expiry, provider revision and digest. Types provisional pending store/session audit.
## Verification algorithm
1. Enforce input size, depth, node, attribute and signature-work budgets before expensive work. Parse namespace-aware XML, reject DTD/external entities, malformed attributes, duplicate IDs, ambiguous assertion selection and unsupported critical conditions.
2. Require supported SAML 2.0 profile and exact expected element paths. Verify XMLDSig with a reviewed implementation supporting the selected canonicalization, reference and transform algorithms. Resolve references uniquely within document; reject external references, unsupported transforms and unsigned consumed assertions. Never reconstruct signed bytes from a separate parser or trust KeyInfo as a new authority. Use only registered keys. If no reviewed compatible implementation is available, disable standard SAML authentication; detached signatures remain a separately named, explicitly configured legacy profile, never an automatic fallback.
3. Consume claims exclusively from the verified node. Validate exact issuer, nonempty subject, expected audience (each AudienceRestriction must be satisfied), destination, recipient, bearer confirmation and InResponseTo for solicited login. Reject unsolicited login unless explicitly supported by a separately reviewed profile. Require success status and appropriate authentication context.
4. Require valid IssueInstant and expiry; check NotBefore when present; exclusive NotOnOrAfter boundary, checked integer microseconds and validated nonnegative skew. Reject missing required timestamps, future issue time and excessive age. Do not interpret NameID as verified email without explicit provider policy.
5. Map external attributes only through registered mappings. Atomically consume pending request and assertion replay identifier with session issuance, checking provider revision and revocation. No reusable success on failed commit.
## Recovery and compatibility
Retain replay records through acceptance window and skew; restore must not resurrect consumed assertions. Offline verification only with valid local trust snapshot and replay authority; partitions without exclusive replay ownership deny session issuance. Per-provider budgets isolate expensive XML verification. Public errors use stable codes, no XML or personal claims. Existing detached verification tests remain compatibility tests, not proof of XMLDSig conformance. Migration requires signed fixtures from supported IdPs and explicit profile selection.
## Acceptance tests
- Reject wrong namespace, duplicate IDs, multiple ambiguous assertions and malformed XML.
- Reject unsigned assertion even if another node has a valid signature.
- Reject unsupported transforms, external references and unregistered keys.
- Valid signed fixture maps only the verified assertion.
- Reject missing/invalid expiry, future issue time and exact expiry boundary.
- Multiple audience restrictions must each match.
- Reject mismatched recipient, destination or request ID.
- Concurrent replay attempts issue at most one session; crash recovery preserves consumption.
- Unmapped roles and unverified email do not grant privileges.
- Oversized XML and exhausted crypto budget fail safely without affecting another organisation.

## D4 gate
Resolve nested instructions, exact shared types, storage transactions, all consumers and dependency approval; reconcile tests and migration before declaring D4. No runtime tests executed.
