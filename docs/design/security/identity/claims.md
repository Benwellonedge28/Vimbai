# Verified claims contract
Status: D2 candidate; proposed Safe Rust interface, not existing exports. Authority: platform identity; consumer: zero-trust enforcement.md.

```rust
pub struct VerifiedContext { principal: PrincipalKey, session: SessionKey, issuer: AuthorityKey, audience: DeploymentKey, revision: AuthorityRevision, authenticated_at_us: i64, expires_at_us: i64, assurance: Assurance }
pub enum ClaimError { InvalidCredential, WrongIssuer, WrongAudience, Expired, NotYetValid, Replay, Revoked, Unavailable, BudgetExhausted, UnsupportedAlgorithm }
pub trait ClaimVerifier { fn verify(&self, credential: &CredentialInput, expected: &TrustBinding, now_us: i64) -> Result<VerifiedContext, ClaimError>; }
```
Logical type names require reconciliation with existing identity exports. Fields private; no public constructor, Deserialize or Debug exposing credentials. Only verified authority creates context. Book membership, roles and resource attributes are resolved by their owners, not accepted from caller JSON. MFA assurance records verified method, time and session binding, not a boolean asserted by caller. Delegation requires explicit actor and subject, scope and expiry.

## Verification sequence
1. Select configured issuer, audience, credential class and algorithm policy from local trust configuration, never token-controlled URL. Bound input size and parse strictly; reject duplicate security-critical claims and unsupported algorithms.
2. Select trusted key by configured issuer and key identifier; validate algorithm/key compatibility, signature and issuer/audience. Unknown key permits bounded refresh from configured endpoint only; no unsigned fallback. Validate exp, nbf, iat with checked arithmetic and configured leeway; bind nonce where protocol requires it. SAML verification must bind consumed assertion to verified signed content; reject unsupported canonicalization or ambiguous assertion structures.
3. Resolve immutable issuer/subject mapping, check principal status, session revision, revocation and required assurance. Consume replay-sensitive nonce atomically. Construct opaque context; derive resource scope separately. At commit recheck context revision and expiry against local authority.
4. Offline: locally verified session or signed scoped grant with explicit expiry, policy revision and revocation freshness requirement. Remote-dependent high-risk operations remain pending when freshness cannot be proven. Never extend expiry merely because network is absent. Clock rollback or untrusted time denies time-dependent operations until recovered.

## Failure and privacy
Return stable error codes with localized safe messages; do not expose whether unrelated account exists. Key refresh failure does not authorize unknown key. Bound concurrent verification and memory with configurable deployment budgets; exhaustion is explicit error. No credentials in audit; record authority, scoped principal reference, assurance class, decision and revision. Cache keys by issuer and key revision, never across unrelated trust domains. Recovery invalidates stale caches.

## Acceptance
C1 forged body roles/MFA cannot alter context. C2 wrong audience or issuer rejects even with valid signature. C3 unsupported algorithm rejects. C4 replayed nonce rejects. C5 expired offline grant rejects. C6 clock rollback cannot extend grant. C7 unknown key during outage rejects. C8 revocation between evaluate and commit prevents mutation. C9 ambiguous SAML signed content rejects. C10 budget exhaustion cannot yield context.
