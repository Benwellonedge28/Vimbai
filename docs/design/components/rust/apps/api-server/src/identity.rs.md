

# Identity evidence at the API boundary

## 14.1 Document identity

**Work package** Identity evidence at the API boundary · P2, P6, P8

**Status and readiness** D2 candidate, proposed local design for review. Target D4.

**Source path** `rust/apps/api-server/src/identity.rs` · **Design path** `docs/design/components/rust/apps/api-server/src/identity.rs.md`

**Source revision** `0801fdb6807c99f985a6a8ace878cf9de42345c6` · **Git object** `94be4da84f70d7771c4a8214abe42b76c562a930` · **Review** Selected declarations and key, account, token, session, audit and refresh paths. Remaining handlers pending.

**Authority and responsible component** API server. Tenancy owns membership under ADR-010. Identity owns authenticated principals. Storage commits receipts under ADR-007.

The accepted repository ADRs govern this supplement. Proposed interfaces and test names below describe future work.

## 14.2 Purpose and scope

Own identity transport adaptation and response envelopes. The identity crate owns authentication semantics, key selection and evidence. The adapter store owns atomic persistence of challenge/session changes and audit receipts.

## 14.3 Existing implementation

`secret` falls back to a fixed development value. `caller` verifies a bearer token with the configured secret, checks access-token kind and active account state. `Live` keeps refresh, reset, MFA and session state in process memory. `sign_in_answer` assembles tokens and session state separately from account/audit writes. `refresh_token` reads then removes the previous token across mutex acquisitions and later installs a replacement. `spend_recovery` changes persisted account data and invokes audit separately. `audit` discards store errors. The route/handler map and relevant account and runtime paths were examined, with no whole-file claim.

## 14.4 Architectural design

Move security-critical transition decisions into the identity authority and require a durable identity mutation plan. Bind public projections to the verified outcome. An access request produces authenticated context for the protected route. Administrative authorization remains an independent scoped decision. Explicit dev/test mode may provision temporary keys from secure entropy according to deployment profile.

## 14.5 Directory and file structure

`identity.rs` maps routes/headers to platform identity requests. Identity crate specs for `claims.rs`, `session.rs`, `mfa.rs`, `recovery.rs` and `store.rs` own protocol details. `database/src/lib.rs` owns the atomic adapter. Tenancy gate owns route access checks. Local runtime provisions deployment identity instead of introducing an independent crypto scheme.

## 14.6 File-level specifications

Use an identity-issued `AuthenticatedContext` with verified issuer, audience, subject, session reference, authentication strength, observed revocation watermark, expiry and deployment scope. Implement an identity adapter over the storage contract with operation-specific grant types. Return a public session DTO only after authoritative commit. Where commitment is uncertain, resolve using an opaque operation token and reauthenticate for any sensitive response.

## 14.7 Behavioural contracts

Validate key/issuer/audience/credential category, account security revision, authorization freshness and local profile before invoking a protected service. Consume challenge, advance credential replay state, write session or rotate/revoke refresh family, and commit audit evidence atomically. Independent processes compete through revision and durable uniqueness, with one winner. No proof consumed on a confirmed rollback. A token presentation that cannot be re-created safely from a receipt follows an explicit restart/login recovery path.

## 14.8 Data contracts

Persist token verifiers and structured metadata under identity-owned encryption policy, never raw refresh/reset tokens in protected history. Store immutable subject IDs, time/expiry, credential revision, session revocation value, operation identity and default failure policy. Map malformed stored rows to protected integrity errors instead of missing-user semantics internally.

## 14.9 Financial invariants

Identity authenticates preconditions only. A session cannot claim posting, approval authority or tenant membership. Financial flows separately enforce scope, action, ledger and receipt rules.

## 14.10 Error handling

Keep externally visible authentication failures bounded and resistant to identity disclosure. Distinguish malformed request, invalid credentials, indeterminate authority and challenge already spent in protected telemetry. Do not leak DSN, credential, challenge value or account data in errors. Securely deny when the storage dependency is unavailable.

## 14.11 Integration

Compose with the existing identity crate interfaces, real SQL receipt implementation, Go/local gateway flow and API boundary. Publish signed assertions only under the approved deployment key. Server boot verifies configured key identity and available durable state before reporting readiness.

## 14.12 Migration

Retire in-memory session transition paths under a versioned cutover; require reauthentication where old evidence cannot meet the new contract. Do not preserve a fixed fallback key as a production credential. Migration preserves supported durable accounts and advances revoked/rotated watermarks before accepting the new session profile.

## 14.13 Security and privacy

Protect privileged role endpoints, credential recovery and challenge replay paths with separated capabilities and source evidence. Set trusted anti-replay and rate-limiting policy independently of user-controlled IDs. Preserve secret redaction and role/evidence minimization from ingress through audit archive.

## 14.14 Resource management

Use bounded challenge/rate-limit storage and eviction only where replay safety survives. Apply deadline and work budgets for expensive password verification. Detect clock rollback and handle according to local security profile. Expiration policy is deployment-configurable within approved protocol bounds.

## 14.15 Implementation sequence

Resolve key, authority and identity storage contracts → implement authenticated context and typed handler projection → migrate challenge, refresh and audit transitions → validate cutover and restart across hosted and local profiles.

## 14.16 Verification

Plan `production_without_key_refuses_readiness`, `refresh_race_commits_one_successor`, `challenge_spend_and_session_commit_together`, `credential_change_revokes_old_context`, `direct_api_authenticates_service_context` and `recovery_preserves_revocation_after_restart`. Run required tests across independent processes and both durable backends when implemented.

## 14.17 Acceptance criteria

D4 requires complete identity handler inventory, approval of token/session compatibility, key profile and durable commit semantics. Integration verifies that success requires committed storage evidence. Security freeze requires reviewed issuer configuration and concurrency/replay tests. Resilience freeze requires session recovery evidence from crash and restart.

## 14.18 Outstanding decisions

Complete the remaining identity handlers and gateway interoperability. Resolve refresh-response delivery contract and per-profile revocation configuration. No runtime tests or freeze.
