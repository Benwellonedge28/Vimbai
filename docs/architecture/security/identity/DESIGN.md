# Identity authority and authentication boundary
Status: D2 candidate; D4 target. Batch 359. Pinned commit 0801fdb6807c99f985a6a8ace878cf9de42345c6.

## Source evidence and ownership
Platform identity lib.rs (491486e9860d51f01bded373ca28700e6c6466b7) exports accounts, claims, clock, crypto, discovery, error, i18n, idp, jose, mfa, password, recovery, saml, session, store, totp. Domain identity lib.rs (7e96a4a12550c0dc7b53add62599fc37deea37bb) exports kyc. SSO.md (faf18c9b275fd2fecd3384ef573d3b5c2d13d556) documents caller-owned stores and token verification. These are inspected boundaries, not verified runtime guarantees.
Platform identity owns proof of principal and session lifecycle; KYC owns scoped financial evidence, not authentication or grants. RBAC owns role assignments; ABAC owns attribute rules; zero-trust enforcement owns the final operation gate. No second account registry. Personal Books require no compulsory KYC unless a specific regulated operation requires it. A deployment can authenticate locally without a central Vimbai service.

## Lifecycle and integration
Bootstrap local authority through explicit administrator ceremony with recorded recovery configuration. Register stable principal independent of mutable email, map external identity by configured issuer and subject, authenticate, establish session, resolve Book membership separately, construct verified context, evaluate operation, revalidate at commit. Disable principal or revoke session increments authority revision and invalidates dependent grants. Deletion retains only legally required evidence and revokes credentials. Recovery never grants additional Book rights. Workload and human principals have distinct credential classes. Federation is opt-in, with issuer trust scoped to deployment and audience; no implicit cross-organisation grants.

## Threats and resilience
Account takeover, token substitution, issuer confusion, replay, stale revocation, recovery abuse, malicious administrator and cross-Book identity collision are explicit threats. Isolate credentials and session state by deployment, encrypt sensitive storage, never log raw tokens, passwords or recovery codes. Use configurable attempt budgets and bounded queues per principal and deployment; do not silently lock unrelated tenants. On unavailable identity store deny new protected sessions; existing offline sessions follow claims contract. No central availability dependency. Restore must preserve revocations or invalidate all affected sessions by rotating authority epoch. Recovery evidence is scoped and tamper evident.

## Acceptance
I1 same email at different issuers does not merge accounts. I2 KYC profile cannot grant access. I3 local personal Book authenticates without external network. I4 disabling one deployment does not revoke another deployment's sessions. I5 restored pre-revocation backup cannot resurrect revoked credentials. I6 recovery cannot expand role grants.

## D4 blockers
Inspect accounts, claims, session, store, recovery, crypto, manifests, nested instructions, API/local-runtime callers and persistence. Reconcile canonical IDs and exact interfaces before freezing. No tests executed.
