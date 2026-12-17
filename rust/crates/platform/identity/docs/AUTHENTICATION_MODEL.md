# Platform identity authentication model

**Status:** Proposed design; blocking legacy-path and integration findings remain open.  
**Baseline:** Vimbai commit `ddae2b599eecf9032955ce2d6fa2698e358ccd1d`.  
**Authority:** [Platform Identity Design](../PLATFORM-IDENTITY-DESIGN.md), §§13–34, 39–53, 56–61, 68–70, 75, 79–80 and 85–90.

## Model and state transition

An authentication attempt binds one trusted authority, an intended principal or unresolved principal lookup, requested method and purpose, applicable Security requirements and a trusted runtime time source. Purpose is carried across challenge, provider response and token verification. Authenticating a human, device, service, workload or automation principal uses the separately approved method and scope for that principal class; no protected action is authorized by a class label.

| Step | Required behavior |
|---|---|
| Intake and primary verification | Scope the attempt without leaking identifier existence. Preserve support for username/email and deployed bcrypt hashes where safe. Successful legacy verification may trigger reviewed rehash without reenrolling everyone; invalid credentials never upgrade the attempt. |
| Additional factors | Requirements originate with Security, and Identity executes them. Issue only purpose-bound continuation evidence after primary verification when a factor is needed. A continuation is neither an access token nor an active session. |
| Factor completion | Accept only a verified method with matched proof and current attempt, principal, factor and expiry binding. Consume a single-use challenge/time step or recovery code atomically with the appropriate evidence/session transition. Apply current retry/lockout policy and approved time; a client timestamp cannot authorize a stale factor. |
| Success | Publish a scoped evidence reference: principal and authority, completed methods/factors, trusted authentication instant, freshness/validity, limitations, credential/session links and provider provenance where relevant. Keep secrets and raw assertions out of evidence. Authorization still belongs to current downstream owners. |
| Failure, expiry or undecided state | Distinguish denied, needs factor, deferred and unresolved as conceptual outcomes; final names remain subject to owner contracts. An unavailable provider or disputed transaction cannot produce positive evidence. Where completion may have committed, resolve original operation before retry rather than consume a factor or create a session again. |

## Baseline reconciliation rules

- [`accounts.rs`](../src/accounts.rs.md) supports username/email authentication, bcrypt compatibility, inactive-account rejection and MFA continuation. It also has permission-bearing access tokens and bound MFA token code. Preserve interoperable safe behavior, but role/permission fields in old tokens must not substitute for current Access Control, Tenancy or Security verification.
- [`mfa.rs`](../src/mfa.rs.md) still preserves a legacy path that treats a syntactically valid six-digit value as verification for an enrolled user. Do not retain that behavior as a compatibility fallback. [`totp.rs`](../src/totp.rs.md) verifies against factor material and reports the matched time step; use the verified step with atomic replay protection. [`recovery.rs`](../src/recovery.rs.md) has hashed, single-use recovery-code semantics. Do not expose plaintext recovery codes after enrollment or allow recovery to implicitly widen privileges.
- [`session.rs`](../src/session.rs.md) models expiry, idle bounds, rotation, capacity and auditing; [`durable_session.rs`](../src/durable_session.rs.md) has graph-backed hosted session operations and a TOTP-bound creation path. Preserve intended expiry/revocation, issuance and audit semantics while reconciling actual adapters into one authoritative logical lifecycle. Parallel representations are not proof of consistent revocation.
- [`claims.rs`](../src/claims.rs.md), [`jose.rs`](../src/jose.rs.md), [`idp.rs`](../src/idp.rs.md) and [`store.rs`](../src/store.rs.md) carry trust boundaries for provider registration, signed claims and provider-specific authentication. Bind to registered issuer, approved algorithm/key, exact audience and token purpose, validating freshness and revocation with the applicable owner. A parsed claim alone is not a signed or authorized fact. Optional protocols or discovery modes stay disabled until independently qualified.

## Offline and privacy requirements

A local/offline attempt may return only qualified local evidence under a bounded approved policy; record its freshness limits and lack of remote confirmation rather than treating it as a newly verified external identity. Re-entry to remote or sensitive operations must consult current revocation/assurance and access evidence. Never treat access to credentials or book files as permission to reveal contents. Identity audit data records event references, safe disposition and effective policy/scope, not raw passwords, codes, token material, keys or identity documents.

Use Safe Rust for new implementation. Real provider, clock, transaction, Security and gateway binding are still independent prerequisites; see [Verification](VERIFICATION.md).
