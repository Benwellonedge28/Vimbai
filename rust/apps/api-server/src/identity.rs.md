# identity.rs design contract

## As built, 2026-12-26

This section describes the current code for the points listed. Everything below it is the earlier design and review history.

| Rule | Where it is tested |
| --- | --- |
| Five wrong second-factor codes stop the checking for 15 minutes, answered 429 with the wait | `wrong_second_factor_codes_are_paused_and_a_fresh_sign_in_does_not_start_the_count_again` |
| Signing in with the password again does not start the count again, and a right code does | the same test |
| Turning the factor off, and confirming a sent code, use the same count | the same test, for turning it off |
| A code for `sms` or `email` is sent through the message gateway and is in no answer and no audit record. Until 2026-12-27 it was sent to nobody and written into the audit record | `a_code_goes_to_the_person_and_to_nobody_else` in `rust/apps/api-server/tests/code_delivery_http.rs` |
| When a code cannot be sent, the person is told so (503) and the code is put out of use | the same test |
| A new code puts the older one out of use, and a code turns on only the factor it was sent for | the same test |
| Codes keep going to the address the factor was turned on with, also when the phone number of the account changes | the same test |
| A factor in use is turned off, with a code from it or a recovery code, before another takes its place (409) | the same test |
| A factor whose codes are sent gets recovery codes as well | the same test |
| With a gateway, a code for a new password goes by email and stays out of the audit record. Without one it is still written there, because nobody could get back in otherwise | the same test, with a gateway |

Codes are kept in memory: a restart puts the open ones out of use, and a second engine behind the same address does not know them.
The count is held in memory, like the password count beside it: a restart clears it, and two engines behind one address count separately.

**Contract:** TRUST7-002 · **Owner lane:** API server · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/src/identity.rs). Pinned source sampled (f78323dae2e34b7983d11a377788a7b7db635280). Opening lines were sampled; proposed behavior and test coverage below are not verified runtime claims.

## Owned behavior

Bind enrollment, authentication and continuation to current scoped Platform Identity evidence; no HTTPS route acceptance can issue implicit authorization.

## Boundary and compatibility

The API enforces public versus protected routing and delegates current identity, scope, effect and storage decisions to the owning components. Acceptance means route behavior, not production verification. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

IdentityContinuationNotAuthorized cannot use privileged operations. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST7-002-A1

HTTP sign-in returning factor continuation must not create protected effects. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Reconciled source-bound design clarification (NotRun)

Pinned source: [rust/apps/api-server/src/identity.rs:55](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/apps/api-server/src/identity.rs#L55).

Observed source: Pinned identity source declares an audit-record kind distinct from the account and role declarations.

Required boundary: An audit record reference is not account creation, role change or identity evidence. Retain audit observation and owner state independently and omit secret material from reports.

**File-specific proposed acceptance (NotRun):** Toy identity outcome has audit observation Present and account state Unknown, preserve both without processing actual credentials or account records.

No runtime or authority approval inferred from static source.

## Preserved archived design additions (historical; NotRun)

## Ownership

This file owns the declarations and behavior scoped to this module in [`rust/apps/api-server/src/identity.rs`](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/apps/api-server/src/identity.rs). Start at the pinned review anchor **const ACCOUNT**, line 53; an anchor is not a verified runtime effect.

## Does not own

This file does not own adjacent capabilities or a sibling crate’s authority. Use Safe Rust for implementation and native concurrency at the declared boundary.

## Invariants

Revision 51 source observation at 2187ba166dcc (blob f78323dae2e34b7983d11a377788a7b7db635280): Identity handlers are separate from tenancy and protected journal routes.

Proposed readiness behavior: A valid token proves session identity only; no implied Book access or owner approval.

Revision 21, source observation at 2187ba166dcc (Git blob f78323dae2e34b7983d11a377788a7b7db635280): The provided routes call the legacy attach and detach operations and then audit their result.

Proposed protected behavior: Apply the proposed protected transition rule at authenticated entry and in the storage mutation, not only in UI or audit. Reject ordinary detach for protected Books; loss of reply is resolved by the original intent identity without new authorization side effects. Existing supported organization listing preserves projection boundaries.

Separate accepted input, owner result and projected status; keep existing reader/adapter compatibility. File-specific preservation: Preserve route/status behavior and exact payload; verify direct/proxy equivalence and independent owner receipt.

## Integration

```text
provider input or owner evidence
   ↓
rust/apps/api-server/src/identity.rs
   ↓
qualified view or downstream adapter
```

## Scalability

No semantic limit is imposed on provider result size or supported workload cardinality by this design. Existing limits remain visible compatibility behavior; meter window, output, and retry work explicitly and report a capacity or incomplete outcome.

## Determinism

Use stable identities and explicit ordering/versions; prohibit nondeterministic order from changing persisted meaning or amounts.

## Resource safety

Bound bounded execution and cleanup; release allocations, leases and handles on cancellation or failure. Never weaken current authorization or publish partial success to fit a budget.

## Errors

Distinguish unavailable provider, unsupported shape, incomplete data and an explicit refusal.

## Serialization

Record deployment role, actual artifact/config generations, target profile, cutoff and typed evidence independently. Redact secrets and protected identifiers.

Protected representation: Keep audit success and independent state readback distinct; avoid publishing member details to unauthorized readers.

Keep versioned provider fields, stable IDs and exact types. A placeholder or transport envelope is not a durable owner receipt.

## Testing

Proposed acceptance IDs GW02, GW03 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

Proposed acceptance IDs BT05, BT07, BT13 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

Compare unchanged legacy output with an unavailable provider or incomplete cut; verify no false success. New or proposed checks are NotRun unless qualifying results are identified below.


---




---

## F0445 · rust/apps/api-server/src/identity.rs

[Pinned source](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/apps/api-server/src/identity.rs) · [Owning companion](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/apps/api-server/src/identity.rs.md)

Source Git blob: f78323dae2e34b7983d11a377788a7b7db635280. Companion SHA-256: 8257d04be7f8326af5737c87702060baf104d916cdaf1f4308a5ef5e9f9de609.

[Build context](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/apps/api-server/Cargo.toml): vimbai_api. Review type: source module. Static source verified; runtime NotRun.

#### Review anchors

- [const ACCOUNT, L53](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/apps/api-server/src/identity.rs#L53)
- [const ROLE, L54](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/apps/api-server/src/identity.rs#L54)
- [const AUDIT, L55](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/apps/api-server/src/identity.rs#L55)

Local test declarations located: 3; not executed by this card.

#### Implementation boundary

**Preserve:** Preserve route/status behavior and exact payload; verify direct/proxy equivalence and independent owner receipt.

**View and provider compatibility:** Treat the descriptor/alias as a view or routing hint, not authority. Exercise unchanged legacy route, hidden unsupported action, current authorized scope and wrong-profile denial.

**Evidence required:** Check the qualified same-scope path, missing/expired authority refusal and forbidden cross-scope disclosure. Keep decision, execution and recorded evidence separate. No new fallback from absence.

[Shared Books contract](../../../crates/platform/books/BOOKS-DESIGN.md) · [Verification and blocker rule](../../../../.github/workflows/WORKFLOWS-DESIGN.md). Do not replace the repository companion with this card.

---

## Reconciled contract: Identity evidence at the API boundary

> Merged unchanged from the former design overlay. It names no source revision, so check its statements about existing behaviour against the current code first. Its requirements add to those above. If the two disagree, a binding ADR decides; without one, record the conflict before implementing.



## Identity evidence at the API boundary

### 14.1 Document identity

**Work package** Identity evidence at the API boundary · P2, P6, P8

**Status and readiness** D2 candidate, proposed local design for review. Target D4.

**Source path** `rust/apps/api-server/src/identity.rs` · **Design path** `rust/apps/api-server/src/identity.rs.md`

**Source revision** `0801fdb6807c99f985a6a8ace878cf9de42345c6` · **Git object** `94be4da84f70d7771c4a8214abe42b76c562a930` · **Review** Selected declarations and key, account, token, session, audit and refresh paths. Remaining handlers pending.

**Authority and responsible component** API server. Tenancy owns membership under ADR-010. Identity owns authenticated principals. Storage commits receipts under ADR-007.

The accepted repository ADRs govern this supplement. Proposed interfaces and test names below describe future work.

### 14.2 Purpose and scope

Own identity transport adaptation and response envelopes. The identity crate owns authentication semantics, key selection and evidence. The adapter store owns atomic persistence of challenge/session changes and audit receipts.

### 14.3 Existing implementation

`secret` falls back to a fixed development value. `caller` verifies a bearer token with the configured secret, checks access-token kind and active account state. `Live` keeps refresh, reset, MFA and session state in process memory. `sign_in_answer` assembles tokens and session state separately from account/audit writes. `refresh_token` reads then removes the previous token across mutex acquisitions and later installs a replacement. `spend_recovery` changes persisted account data and invokes audit separately. `audit` discards store errors. The route/handler map and relevant account and runtime paths were examined, with no whole-file claim.

### 14.4 Architectural design

Move security-critical transition decisions into the identity authority and require a durable identity mutation plan. Bind public projections to the verified outcome. An access request produces authenticated context for the protected route. Administrative authorization remains an independent scoped decision. Explicit dev/test mode may provision temporary keys from secure entropy according to deployment profile.

### 14.5 Directory and file structure

`identity.rs` maps routes/headers to platform identity requests. Identity crate specs for `claims.rs`, `session.rs`, `mfa.rs`, `recovery.rs` and `store.rs` own protocol details. `database/src/lib.rs` owns the atomic adapter. Tenancy gate owns route access checks. Local runtime provisions deployment identity instead of introducing an independent crypto scheme.

### 14.6 File-level specifications

Use an identity-issued `AuthenticatedContext` with verified issuer, audience, subject, session reference, authentication strength, observed revocation watermark, expiry and deployment scope. Implement an identity adapter over the storage contract with operation-specific grant types. Return a public session DTO only after authoritative commit. Where commitment is uncertain, resolve using an opaque operation token and reauthenticate for any sensitive response.

### 14.7 Behavioural contracts

Validate key/issuer/audience/credential category, account security revision, authorization freshness and local profile before invoking a protected service. Consume challenge, advance credential replay state, write session or rotate/revoke refresh family, and commit audit evidence atomically. Independent processes compete through revision and durable uniqueness, with one winner. No proof consumed on a confirmed rollback. A token presentation that cannot be re-created safely from a receipt follows an explicit restart/login recovery path.

### 14.8 Data contracts

Persist token verifiers and structured metadata under identity-owned encryption policy, never raw refresh/reset tokens in protected history. Store immutable subject IDs, time/expiry, credential revision, session revocation value, operation identity and default failure policy. Map malformed stored rows to protected integrity errors instead of missing-user semantics internally.

### 14.9 Financial invariants

Identity authenticates preconditions only. A session cannot claim posting, approval authority or tenant membership. Financial flows separately enforce scope, action, ledger and receipt rules.

### 14.10 Error handling

Keep externally visible authentication failures bounded and resistant to identity disclosure. Distinguish malformed request, invalid credentials, indeterminate authority and challenge already spent in protected telemetry. Do not leak DSN, credential, challenge value or account data in errors. Securely deny when the storage dependency is unavailable.

### 14.11 Integration

Compose with the existing identity crate interfaces, real SQL receipt implementation, Go/local gateway flow and API boundary. Publish signed assertions only under the approved deployment key. Server boot verifies configured key identity and available durable state before reporting readiness.

### 14.12 Migration

Retire in-memory session transition paths under a versioned cutover; require reauthentication where old evidence cannot meet the new contract. Do not preserve a fixed fallback key as a production credential. Migration preserves supported durable accounts and advances revoked/rotated watermarks before accepting the new session profile.

### 14.13 Security and privacy

Protect privileged role endpoints, credential recovery and challenge replay paths with separated capabilities and source evidence. Set trusted anti-replay and rate-limiting policy independently of user-controlled IDs. Preserve secret redaction and role/evidence minimization from ingress through audit archive.

### 14.14 Resource management

Use bounded challenge/rate-limit storage and eviction only where replay safety survives. Apply deadline and work budgets for expensive password verification. Detect clock rollback and handle according to local security profile. Expiration policy is deployment-configurable within approved protocol bounds.

### 14.15 Implementation sequence

Resolve key, authority and identity storage contracts → implement authenticated context and typed handler projection → migrate challenge, refresh and audit transitions → validate cutover and restart across hosted and local profiles.

### 14.16 Verification

Plan `production_without_key_refuses_readiness`, `refresh_race_commits_one_successor`, `challenge_spend_and_session_commit_together`, `credential_change_revokes_old_context`, `direct_api_authenticates_service_context` and `recovery_preserves_revocation_after_restart`. Run required tests across independent processes and both durable backends when implemented.

### 14.17 Acceptance criteria

D4 requires complete identity handler inventory, approval of token/session compatibility, key profile and durable commit semantics. Integration verifies that success requires committed storage evidence. Security freeze requires reviewed issuer configuration and concurrency/replay tests. Resilience freeze requires session recovery evidence from crash and restart.

### 14.18 Outstanding decisions

Complete the remaining identity handlers and gateway interoperability. Resolve refresh-response delivery contract and per-profile revocation configuration. No runtime tests or freeze.
