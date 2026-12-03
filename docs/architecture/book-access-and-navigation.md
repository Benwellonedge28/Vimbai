# Open the right Book and show actions the caller can use

Baseline `728f9a22a5371f40fce7278c31566f8a074f2884`. Depends on ADR-010. Land before exposing newly gated actions from 02, 04 and 05.

## Existing behavior

`rust/crates/platform/tenancy/src/access.rs::allows` returns `Access` and checks active organisation membership before falling back to an active Book membership. Its `may_configure` and `may_write` methods are coarse role checks. `rust/apps/api-server/src/tenancy_gate.rs::check` checks membership, and `book_door` provides the membership answer. The fallback observed in code also executes for organisation-owned Books without active organisation membership. ADR-010 describes an organisation-owned Book as using its organisation membership, so resolve that discrepancy explicitly before changing how existing users reach Books.

## Permission model and navigation

The proposal is to preserve active standalone Book assignments and require an explicit organisation-authorized role for access to organisation Books. Inventory organisation-owned Books with users who depend on the fallback, report owners and affected membership edges, and require the owner to retain or remove each grant before switching the Book to the clarified rule. Record the decision and transition in ADR-010 in the same implementation PR. An organisation owner or admin may assign access. A member can inherit only the scope of their documented membership, narrowed by action policy.

| Operation | Proposed authorization |
| --- | --- |
| Read a Book or its reports | Active assignment or permitted organisation inheritance |
| Record ordinary facts | Read access and write capability |
| Change the chart, controls or measures | Explicit configuration ability |
| Reopen a closed period | Explicit period authority, actor and reason |
| Export a backup with pending work | Explicit export capability and available local keys |
| Manage membership | Owner or assigned administrator, with last-owner protection |

Keep `access::allows` the common membership authority. Add server decisions for named actions and attributes such as period state, role and Book. Resolve role and attributes on the server. Apply decisions to real handler entry points including period reopen, sync and backup. Expose a Book-scoped capability response through `tenancy_gate.rs::book_door` with a policy version. The gateway and local runtime use the same semantics. Denial at the client is a presentation choice. The server still refuses a direct request.

In `apps/flutter/lib/app/home_page.dart::_activateBook`, load capabilities before mounting Book actions. Extend `apps/flutter/lib/app/book_services_catalog.dart::BookServiceEntry` with a capability and section. The Book home shows entry points only: Record, Money, Customers and suppliers, Reports, and Book settings. Mount Cash Book, Bank Statement and reconciliation under Money. Mount ageing under Customers and suppliers. Keep existing route destinations and restore selected Book context only after revalidation; clear it on Book switch or revocation.

## Errors and compatibility

Show “You can read this Book, but you need permission to reopen this period.” During offline operation, use a versioned last-known capability state under the chosen offline policy and revalidate queued writes on reconnect. Old clients continue to receive server denials. Roll out the read-only capability response first, then the UI, then each enforcement switch after the membership audit.

## Acceptance tests

- `revoked_org_membership_follows_the_recorded_transition` covers inherited and retained explicit access.
- `a_book_reader_cannot_reopen_a_period_directly` crosses the gateway and engine entry points.
- `switching_books_drops_the_previous_books_capabilities` tests delayed Flutter responses and stale route state.
- Done when every listed action appears in an auditable permission table, access decisions agree across runtimes, and migrated Books preserve their owners.


## Batch 392 — Effective Book scope and fenced access evidence

### 14.1 Document identity

**Work package** Effective Book scope and fenced access evidence · P2.3–P2.5, prerequisite for P9

**Status and readiness** D2 candidate, proposed local design for review. Target D4.

**Source path** `rust/apps/api-server/src/tenancy_gate.rs` · **Design path** `docs/architecture/book-access-and-navigation.md`

**Source revision** `0801fdb6807c99f985a6a8ace878cf9de42345c6` · **Git object** `2672cbf8894508c994d7099e58799c8520e21f2b` · **Review** Complete tenancy gate read. Route composition, role evidence, records entrypoints and Book access policy reviewed.

**Authority and responsible component** P2 tenancy owns Book membership selection under ADR-010, the API owns authenticated dispatch, and storage proves snapshot and fence consistency.

The accepted repository ADRs govern this supplement. Proposed interfaces and test names below describe future work.

### 14.2 Purpose and scope

Prepare the approved separation between organisation and standalone membership for protected sync, Book navigation and receipt reads. Record explicit scope and lifecycle evidence so the same Book is used for admission and execution. ADR-010 remains authoritative, with both owner confirmations from Batch 388. This local draft is unclaimed preparation.

### 14.3 Existing implementation

`tenancy_gate::check` uses path-prefix exemptions and reads two headers. It passes through some missing or unresolved contexts. `lib::routed` passes the tenancy-guarded records router into generic replay and pagination wrappers. `records::scope_of` uses headers while Book entry handlers also extract the path Book. `tenancy::access::allows` reads organisation membership then can fall back to Book membership. These facts describe the current pinned source, without assertions about deployed routing. Existing compatibility tests use MemoryGraph and include a historical detach path.

### 14.4 Architectural design

Use exact route registration, authenticated context, a single scoped evidence read and one tenancy selector. Resolve the target Book before any receipt or cursor lookup, then evaluate the specific action. Use the Book and namespace selected at admission as the only input to the mutation check. Policy issuance and storage verification remain separate. The [sync package](book-sync-at-scale.md) owns the sync stamp and native storage/provider behavior. Earlier ZIP coverage records remain historical references and introduce no separate runtime authority.

### 14.5 Directory and file structure

| Existing file | Planned responsibility |
|---|---|
| `rust/apps/api-server/src/lib.rs` | Compose exact route admission before protected replay or cursor dispatch. |
| `rust/apps/api-server/src/tenancy_gate.rs` | Resolve verified context and invoke tenancy. |
| `rust/apps/api-server/src/records.rs` | Pass the resolved path scope with each classified operation. |
| `rust/crates/platform/tenancy/src/access.rs` | Apply the owner-approved selector from verified evidence. |
| `rust/crates/adapters/database/src/lib.rs` | Provide the typed Book/membership snapshot and protected transaction ports. |
| `rust/apps/api-server/tests/organisations_http.rs` | Exercise protected Book access and migration behavior. |
| `apps/flutter/lib/app/home_page.dart` | Use capability evidence for navigation and invalidate stale Book selection. |

This supplement adds no source file or new directory. Key/provider declarations and migration DDL belong to the existing storage work package.

### 14.6 File-level specifications

Define a private `ResolvedBookOperation` carrying authenticated subject, deployment, qualified path Book, registered operation and request ID. Only validated routing can construct it. A `MembershipQuery` reads Book ownership, selected namespace member, optional device and authority revisions in one consistent view. The tenancy result carries verified scope, namespace and role. The action gate produces allow/refusal using the named action, then passes opaque evidence to the selected provider. Protected writes revalidate under the transaction fence. Context wire transport and mount configuration remain under review.

### 14.7 Behavioural contracts

For sync push/pull, the route path has the Book selector. When an explicit Book header is present it must agree. Missing verified identity refuses access even for empty push, a known batch or a valid-looking cursor. An attached Book checks the owning organisation only and denies a former fallback-only member. A standalone Book uses its own active membership. Invitations that are visible to an eligible invitee stay a separate pre-membership operation and do not permit ordinary Book read or write. Book-less routes get explicit operation classes, independent of string prefix. Withdraw detachment under the approved compatibility plan. Do not surface detachment through a generic Book update.

### 14.8 Data contracts

Use qualified deployment/Book identities, typed ownership and roles, membership and policy revisions, and a storage generation that changes at verified recovery/cutover. Active organisation membership and standalone membership use disjoint namespaces. Keep invite identity and target device separate. For authorization-sensitive operations bind each lookup to its resolved operation; treat missing or invalid evidence distinctly internally.

### 14.9 Financial invariants

Membership permits consideration of the named action. Period, posting and journal authority remain with their existing owners. No protected receipt or replicated ciphertext may stand in for verified authorization or create journal postings. Preserve Book ownership and all existing financial/audit evidence through cutover.

### 14.10 Error handling

Reject mismatched declared selectors with the existing safe malformed-request projection. Map unauthenticated and ineligible actors to stable external refusal without disclosing receipt, cursor or foreign organisation existence. Treat unavailable evidence separately from a genuine absence. No path that receives provider error may fall back to cached authorization. On a stale protected write, obtain a fresh snapshot and reauthorize before retrying the unchanged operation.

### 14.11 Integration

Validate at direct engine, Go-gateway, local runtime and dedicated sync-server entrypoints. Use the same membership selector under all profiles and adapt trusted ingress separately for each. Protected cache hits and sync middleware are below admission. Flutter may show actions from a current Book capability response, but mounts no stale capability after Book switch, sign-out or verified revocation.

### 14.12 Migration

Use the existing qualified snapshot cutover preparation. Survey fallback-dependent Books and clients using detach. Keep old Book memberships and history. Do not auto-enroll into an organisation. Qualify capability request and refresh compatibility before enforcing changes. Close the detach route and client affordance on the approved release schedule without changing any existing Book owner. Treat historical active data and discarded staging distinctly.

### 14.13 Security and privacy

Sanitize reserved scope and seek metadata at trusted ingress. Do not accept identity solely from an unverified header. Derive action from registered method and route. Check tenant scope and current generation before projecting a receipt or lease. Never rely on holder-supplied action labels. Protect diagnostic context and authority revision evidence.

### 14.14 Resource management

Use indexed snapshot lookups, bounded normalized metadata, request deadlines and explicit admission budgets. Avoid unbounded membership scans on the request path. Discovery scans are staged and observable. Migration load must preserve the financial request budget.

### 14.15 Implementation sequence

1. Agree the qualified provider read shape and attach/revision mutation owner.
2. Land the isolated membership selector and stamp codec in their owning packages.
3. Implement exact route classification and compose authority before replay and cursor dispatch.
4. Run access-impact review, migrate supported clients, then qualify provider and runtime entrypoints before any switch.

### 14.16 Verification

Add focused cases in the existing organisations/API/sync and Flutter harnesses. Plan attached_book_cannot_use_standalone_grant, opaque_cursor_does_not_bypass_scope, replay_requires_current_action, no_route_prefix_exemption_for_protected_sync, and book_switch_discards_late_capability. Add a staged scope change and restart case. Assert actual stored effects and visible scope, with synthetic identities. No runtime tests were executed.

### 14.17 Acceptance criteria

Specification passes review when every protected sync entry point has one verified route class and owner, the provider port is concrete and evidence dependencies resolve. Implementation must reject mismatched or revoked scope before receipt/lease disclosure and produce no unauthorized effects. Integration must demonstrate equal results across required runtimes. Operational readiness requires impact audit, rollback/recovery evidence and independently reviewed results.

### 14.18 Outstanding decisions

Membership rule and detach retirement have owner approval. Trusted ingress transport, exact provider signatures, revision migration and release owner checkpoints are open. Current gate and full scope integration remain D2. The ZIP is a design draft without a repository work claim.


## Batch 393 — Authority-changing Book and organisation operations

### 14.1 Document identity

**Work package** Authority-changing Book and organisation operations · P2, prerequisite for P8 and P9

**Status and readiness** D2 candidate, proposed local design for review. Target D4.

**Source path** `rust/crates/platform/tenancy/src/organisation.rs` · **Design path** `docs/architecture/book-access-and-navigation.md`

**Source revision** `0801fdb6807c99f985a6a8ace878cf9de42345c6` · **Git object** `b3bdfa0d0412ef31ab5d9914d82a2413de7ee91b` · **Review** Organisation grant, add_member, attach_book, detach_book and matching public API entries inspected. Related standalone and device operations reviewed.

**Authority and responsible component** Tenancy owns membership and attachment semantics under ADR-010. The database implements the fence in the existing sync work package.

The accepted repository ADRs govern this supplement. Proposed interfaces and test names below describe future work.

### 14.2 Purpose and scope

Define which Book-scoped authority mutations must advance revisions and what evidence is required to qualify the migration. Existing owner decisions stay in force. This is a local unclaimed design draft under AGENTS.md section 8.

### 14.3 Existing implementation

`organisation::add_member` checks the caller and last-owner condition before invoking `grant`, and `attach_book` reads both privileges before a shared-row update. The existing detach helper clears the organisation field. In `offline-sync/src/sync.rs`, update_member, leave_book and accept_invite modify membership using separate row operations. Device registration creates an issued ID and records actor. Ordinary pushes update Book sequence and last_seen_seq. Identity role writes enter through create_role and put_role. These are source observations at the pinned commit, not evidence of deployment state.

### 14.4 Architectural design

Each authority-changing operation uses one revisioned command coordinated through the [sync work package](book-sync-at-scale.md). Evaluate permissions and invariants on the locked state. Classify client display and sync progress fields separately. Conservatively invalidate cursors within the affected scope on genuine revision changes. Never allow owner-facing capabilities to be inferred from generic JSON.

### 14.5 Directory and file structure

| Existing file | Scope |
|---|---|
| `rust/crates/platform/tenancy/src/organisation.rs` | Organisation membership and one-way attachment. |
| `rust/crates/platform/tenancy/src/access.rs` | Select the current membership namespace. |
| `rust/crates/platform/offline-sync/src/sync.rs` | Standalone membership and device actions. |
| `rust/apps/api-server/src/identity.rs` | Registered organisation/role write routes and typed projection. |
| `rust/crates/adapters/database/src/shared.rs` | Legacy shared record facade; route protected mutations through the typed port. |
| `rust/apps/api-server/tests/organisations_http.rs` | Book ownership, access and compatibility test cases. |

No new files are required by this package. The provider design owns scoped persistence and verification.

### 14.6 File-level specifications

A protected command takes resolved deployment/Book or organisation, verified actor, selected action, current authority expectation and typed requested change. The provider returns a definitive commit receipt or classified refusal. A Book authority row holds current owning organisation or explicit Standalone and its revision. Separate actor membership and device binding remain qualified evidence. Last-owner decisions use the complete locked authority state instead of the result of a limited query.

### 14.7 Behavioural contracts

| Operation family | Effect on verified authority |
|---|---|
| Organisation role/status grant, change or revoke | Increment affected membership and owning organisation namespace revisions, once each for a genuine authority change. |
| Standalone membership acceptance, effective role change, revoke or leave | Increment affected membership and standalone namespace revisions. A pending invite remains ineligible for normal Book operations. |
| Book creation | Initialize Book and standalone authority rows and initial owner membership atomically. |
| Attach approved standalone Book | Check expected Book ownership and both authorities; advance Book ownership revision, leave prior standalone grants as history and select owning organisation membership after commit. |
| Detach | Retire the operation and any generic Book ownership rewrite that could substitute for it. Preserve historical evidence. |
| Device registration, revocation, or authorized re-enrollment | Create or advance device authority after verification. Re-enrollment uses a fresh issued identity. Retain the prior device evidence. |
| Effective policy publication | Advance the applicable policy revision only when the active authorization rules change. |
| Cursor/sync watermark, display name, note or audit delivery | No authority revision from the progress or display update alone. |

Revocation and last-owner protection are checked under the same fence as the committed change. A repeated no-op updates no authority counter. If a command has two genuine changes in the same revision category it still increments the category once for that command. No default stale-cache fallback.

### 14.8 Data contracts

Membership states and roles use namespace-specific types. Identity is qualified by deployment, Book or organisation and subject. Keep exact integer revisions and identity-bound tombstones; never recreate a revoked device or member with a reset revision in the same authority generation. Separate issued device owner and current sequence/acknowledgement counters.

### 14.9 Financial invariants

Authority mutations cannot post, rewrite journal history or renumber a sync receipt. Existing financial ownership and historical evidence survive membership changes. Check receipt eligibility independently using current rights.

### 14.10 Error handling

Return a typed invalid scope/role, denied action, owner invariant conflict, stale authority, exhausted revision or provider unavailable. No partial effects on refusal. Replay under current authorized action only. Redact identities from public failure projections.

### 14.11 Integration

Classify current route families and direct engine callers, legacy shared mutation paths, file import and staging. The application dispatches pure domain semantics through the qualified authoritative port. Authenticated gateway, direct and local runtime routes agree on scope; a client display hint cannot grant access.

### 14.12 Migration

Before switching a Book, audit its standalone fallback users and detach consumers. Obtain explicit owning-organisation grants where approved; preserve previous grants as history. Leave current attachment unchanged and withdraw detachment under explicit compatible rollout. Legacy mutators must be disabled for the qualified provider mode before relying on the new revisions.

### 14.13 Security and privacy

Protected role, status, ownership and device fields may only be modified by authorized semantic commands within the verified fence. Last-owner policy cannot be changed through generic record merging. Membership revocation expires current evidence without deleting older receipts. Keep session and policy verification independent.

### 14.14 Resource management

Use scoped indexes, budgeted snapshot paths and bounded retries. Do not assess the last-owner invariant from a capped match. Handle concurrent requests with checked revisions rather than widening authority on timeout.

### 14.15 Implementation sequence

Enumerate all relevant writers → finalize semantic transaction and revision carriers → integrate role and Book mutations and route checks → qualify client transition and both providers.

### 14.16 Verification

Plan last_owner_concurrent_demotion_refused, attach_cannot_race_ownership, revoke_invalidates_prior_device_authority, progress_updates_preserve_cursor_stamp, and detached_route_cannot_mutate_owned_book. Check actual outcomes and protected data at both real runtime boundaries and provider transactions.

### 14.17 Acceptance criteria

D4 requires complete current writer inventory and proven mutation interlocks, provider row schema, identity and device binding and compatible rollout. Product implementation must preserve last-owner, approved attachment, device and role invariants across concurrent mutations. Deployment requires complete conformance evidence.

### 14.18 Outstanding decisions

Mutator coverage, trusted identity and device registration handoff, authority migration and provider qualification remain open. No runtime tests, preflight or change to repository state.


## Batch 394 — Authority writer inventory and activation gate

### 14.1 Document identity

**Work package** Authority writer inventory and activation gate · P2 and P6, prerequisite for P9

**Status and readiness** D2 candidate, proposed local design for review. Target D4.

**Source path** `rust/apps/api-server/src/identity.rs` · **Design path** `docs/architecture/book-access-and-navigation.md`

**Source revision** `0801fdb6807c99f985a6a8ace878cf9de42345c6` · **Git object** `94be4da84f70d7771c4a8214abe42b76c562a930` · **Review** Role create/update and session/token revocation reviewed with organisation handlers and earlier sync sources. Whole-file and all-deployment writer coverage remain open.

**Authority and responsible component** Identity owns authentication and role publication, tenancy owns Book access, and providers enforce the qualified writer contract.

The accepted repository ADRs govern this supplement. Proposed interfaces and test names below describe future work.

### 14.2 Purpose and scope

Identify authoritative mutation entry points for role, session, ownership, membership and device evidence. Keep the existing architecture ownership and the approved organisation-only membership and detachment retirement. Local unclaimed preparation under AGENTS.md section 8.

### 14.3 Existing implementation

Identity create_role and put_role use generic RoleDef writes, discard the write result and make a separate audit call. revoke_token removes refresh state from live memory and revoke_session removes live session state. These methods do not prove distributed revocation or shared fencing. The current generic shared facade also supports Book updates, and Dump::restore uses reinstatement rather than domain commands. Observations are pinned source behavior, with deployment configuration still unqualified.

### 14.4 Architectural design

Route every authority change into a registered typed writer, or block profile activation if a relevant writer cannot participate. A global policy revision records publication of rules actually consulted by the protected action. Credentials, sessions and device identity have distinct ownership. Current session checks must have a qualified consistency contract before writes can claim revocation ordering.

### 14.5 Directory and file structure

| Existing file or path | Responsibility |
|---|---|
| `rust/apps/api-server/src/identity.rs` | Bind authenticated actor and named action; publish or revoke under the approved identity contract. |
| `rust/crates/platform/tenancy/src/organisation.rs` | Organisation grants, last-owner protection and one-way attachment. |
| `rust/crates/platform/offline-sync/src/sync.rs` | Standalone membership, device and sync operation eligibility. |
| `rust/crates/adapters/database/src/shared.rs` and `src/lib.rs` in the same crate | Generic record restrictions and protected semantic entry points. |
| `rust/crates/adapters/database/src/dump.rs` and `rust/apps/store-move/src/lib.rs` | Verified isolated import and activation workflows. |

Use existing integration and provider test directories. No new implementation locations are proposed.

### 14.6 File-level specifications

Maintain a writer register with source symbol, route or alternative call path, affected authority fields, expected revision/category, lock acquisition, transaction/audit owner, activation disposition and related test. Distinguish verified source inventory from qualified deployment coverage. The port and row semantics are specified in [Book sync](book-sync-at-scale.md).

### 14.7 Behavioural contracts

| Writer family inspected | Required disposition for activation |
|---|---|
| Identity role catalog create/update | Publish effective policy and policy revision with definitive result and audit. Protect system roles. A label-only edit leaves the revision unchanged. |
| Identity subject role assignment and external RBAC/ABAC publication | Inventory actual runtime consumers and fence every policy source read by the action. Unknown publication path blocks activation. |
| Identity refresh/session revoke | Prove current revoked status and ordering with protected mutations. Live in-process state alone cannot qualify a distributed profile. |
| Organisation membership and one-way attachment | Route through scoped command, preserve last-owner invariant and retire detach. |
| Standalone membership, issued device authority and Book retirement | Route through typed port. Preserve inactive evidence. Do not reuse issued device identity. |
| Generic patch/delete and direct provider callers | Enforce protected fields and scopes at the adapter boundary in the qualified profile. Prove no remaining generic authority mutators. |
| Restore, cutover and bootstrapping | Stage outside active namespace, verify the revision and receipt history, then publish using fenced activation. |
| Display, audit delivery and acknowledged watermarks | Keep outside effective authorization changes unless a separate supported mutation changes protected facts. |

On refusal or unconfirmed persistence, do not report a successful authority change. A failed role write must never be exposed as a new effective policy. Reauthorize protected replay and cursor reads independently.

### 14.8 Data contracts

Keep a typed scope and subject, policy input provenance, exact revisions, issued device and current generation. Preserve permission ordering and recorded history where relevant. Compare effective policy from the canonical evaluator. Do not compare display JSON or unverified headers for permission changes.

### 14.9 Financial invariants

A role or session transition never changes posted ledger state or an immutable receipt. Access migration preserves existing Book ownership and histories. No operation in this package initiates money movement.

### 14.10 Error handling

Classify invalid action, absent or malformed subject state, stale authority, unavailable verification, last-owner conflict, uncertain commit and degraded runtime profile. Externally mask protected scope and receipt existence as appropriate. An unavailable provider cannot be treated as a successful write.

### 14.11 Integration

Bind hosted, local and direct API routes to the same operation classifications. Verify identity providers and policy publishers per supported deployment profile, including import workers. Introduce no dependency from offline sync back to the tenancy package.

### 14.12 Migration

Inspect released clients and legacy writers, record access loss for former fallback-only membership and have the owning authority review it. Stage without affecting active state. Review data and older writer exclusion before enabling strict mode. Preserve historical detachment and remove modern detachment pathways explicitly.

### 14.13 Security and privacy

Verify current actor, route, scope and capability before a status read or mutation. Keep receipts accessible only within current authorization. Bind revocation to shared evidence or gate the profile. Protect logs and privilege separation, including worker and restore identities.

### 14.14 Resource management

Authority writes use budgeted row sets and bounded retry/deadlines. Any background writer inventory runs through reported source and deployment evidence. Do not interpret bounded grep or scans as proof of completeness.

### 14.15 Implementation sequence

Finish the writer inventory and policy/session publication ownership, wire the semantic port, migrate supported routes, and qualify enforcement across providers and runtime entry points.

### 14.16 Verification

Plan `role_change_publishes_policy_only_after_commit`, `failed_role_write_cannot_return_created`, `unqualified_live_revocation_blocks_profile`, `restore_cannot_write_active_authority` and `legacy_detach_routes_do_not_mutate_attached_book`. Verify address and alternate worker/admin paths with real storage. Retain default behavior tests for compatible routes.

### 14.17 Acceptance criteria

Integrated D4 requires an approved complete writer register and independent review of each path. Operational readiness requires genuine session and policy publication/revocation evidence, target provider tests and current compatible client cutover. A listed function is source evidence only.

### 14.18 Outstanding decisions

Direct writer completeness, external identity/session consistency and deployed action-policy publication remain D2. No implementation, runtime tests, preflight or repository submission.


## Batch 395 — Verified session evidence for protected sync

### 14.1 Document identity

**Work package** Verified session evidence for protected sync · P2 and P6, prerequisite for P9

**Status and readiness** D2 candidate, proposed local design for review. Target D4.

**Source path** `rust/crates/platform/identity/src/accounts.rs` · **Design path** `docs/architecture/book-access-and-navigation.md`

**Source revision** `0801fdb6807c99f985a6a8ace878cf9de42345c6` · **Git object** `bbe48512ca0bedd68a525eb2926fd070c80cd8b1` · **Review** Token issuance/verification and relevant API sign-in, refresh, revoke and caller logic reviewed. Go ingress and SSO session owners checked separately.

**Authority and responsible component** Platform identity owns credential and session authority; Book access uses its verified evidence under ADR-010.

The accepted repository ADRs govern this supplement. Proposed interfaces and test names below describe future work.

### 14.2 Purpose and scope

Define which authenticated session facts are admissible for protected sync and what they mean on revocation. This is unclaimed local design preparation under AGENTS.md section 8. The confirmed organisation membership and detach rules stay in force.

### 14.3 Existing implementation

`accounts::issue_access_token` signs subject, access type, timestamps and compatibility role/permission metadata. The shown token contains no session reference or explicit issuer/audience claim. `identity::sign_in_answer` creates a separate in-process session after issuing the token. `caller` verifies access type and active account status. Refresh and session revoke manipulate in-process maps. The existing SSO SessionStore is a separate in-memory authority with absolute and idle expiry behavior. None of these inspected paths demonstrates a provider-shared v2 revocation transaction.

### 14.4 Architectural design

Use a versioned protected credential profile with authenticated session binding. Engine admission verifies protected operation and the credential under an approved profile. It constructs private credential evidence and passes it to the live session authority. Go gateway may forward the same authenticated credential through the approved protected connection; compatibility identity headers alone cannot construct proof. Local runtime uses the same verifier and provider-owned evidence. A session record or a stamp is never bearer authorization.

### 14.5 Directory and file structure

| Existing location | Planned responsibility |
|---|---|
| `rust/crates/platform/identity/src/accounts.rs` | Issue and verify approved credential profile; retain explicitly scoped legacy handling. |
| `rust/crates/platform/identity/src/session.rs` | Own session semantics and integrate the durable session provider. |
| `rust/apps/api-server/src/identity.rs` | Compose sign-in, rotate/revoke and typed authenticated context; report only confirmed results. |
| `gateway/go/middleware/auth.go` | Sanitize ingress and enforce the qualified credential forwarding profile. |
| `rust/apps/api-server/src/tenancy_gate.rs` | Resolve exact operation and Book membership before proceeding. |
| `rust/apps/api-server/tests/identity_http.rs` | Exercise real verified credentials and lifecycle integration. |

This draft needs no new runtime directory. Provider layout and write order are in the [existing sync work package](book-sync-at-scale.md).

### 14.6 File-level specifications

Use private `VerifiedSessionCredential` containing deployment, accepted issuer/audience, subject, session ID, credential issue epoch and signed expiry. A typed credential verifier rejects missing or malformed required fields before constructing it. Do not read actor, issued session, issuer, audience or kind from an unverified header. Device binding comes from the separate qualified sync profile. Expose the minimum safe fields to the provider verifier. Callback receives facts only and does not query another service under transaction locks.

### 14.7 Behavioural contracts

For protected operations require verified access type, supported issuer/audience/deployment and a durable current binding. Legacy tokens without this binding need reauthentication or a separately qualified transition. Challenge/refresh credentials do not authorize reads/writes. Use typed role and action evaluation on live state; compatibility token permissions are presentation metadata. Session revocation retires its current credential binding, while a refresh-only revoke disables future refresh and has no implicit all-session guarantee. A product sign-out that promises both must revoke session and its refresh family in a single confirmed operation.

### 14.8 Data contracts

Keep durable scope and subject, non-reused session identity, exact authorization epoch, account eligibility, expiration fields and independent audit. Store no recoverable bearer token in these rows. Refresh is one-time with atomic successor state under the same session family. Rotation of the refresh credential without invalidating the session does not silently reset its authorization epoch. If rotation intentionally invalidates prior accesses, advance the epoch and require the newly registered binding. Restore preserves revoked/superseded states or establishes a new verified authority generation with old credentials ineligible.

### 14.9 Financial invariants

Receipt access requires an eligible current session and Book/action rights. A different eligible session of the same authorized actor/device may resolve prior effects under the original batch identity. Revocation cannot rewrite entries, receipts or posted ledger records.

### 14.10 Error handling

Distinguish invalid credential, revoked, expired, stale epoch, unavailable authority and corruption internally. External failures mask sensitive details and disclose no Book, receipt or session metadata. Never silently substitute gateway assertions, token claims or cached state after a live verification failure.

### 14.11 Integration

Verify hosted, direct and local runtime transport with the same scope and session contracts. For protected sync v2 no process may bypass the definitive provider session check. Continue to use existing membership and device action owners. Requalify route allowlists before activation.

### 14.12 Migration

Inventory old credential issuers, login clients, sign-out expectations and any external SSO/identity profile to be adopted. Stage durable authority and protected contexts ahead of route switch, and require reauthentication where older tokens lack evidence. Preserve signed-out state. Support recovery only after the source of revocation and epoch truth is qualified.

### 14.13 Security and privacy

Validate credentials with approved existing implementations and dependency policy. Use trusted clock and server-side binding, and suppress raw token, refresh secret and key material from diagnostics. Do not conflate Book tenure, membership, device trust and session state.

### 14.14 Resource management

Apply profile budgets to credential and header lengths, rate admission, bounded session lookups and timeouts. Bound live verification and fail closed on protected operations when the dependency is unavailable.

### 14.15 Implementation sequence

1. Settle credential profile and durable session identity ownership.
2. Land verified context adapter and session/refresh transaction lifecycle.
3. Qualify protected sync ordering and legacy reauthentication rollout.
4. Run identity, cross-runtime, multi-provider and restore conformance before enablement.

### 14.16 Verification

Plan `legacy_token_has_no_protected_sync_context`, `refresh_credential_cannot_act_as_access`, `signout_revokes_promised_family_and_session_atomically`, `rebound_device_cannot_resolve_old_scope`, and `an_eligible_new_session_can_resolve_original_receipt`. Test lost responses and rollback at owner-defined fault boundaries. Existing tests document legacy responses but do not qualify the proposed profile.

### 14.17 Acceptance criteria

D4 requires approved token and transport profile, complete writer and revocation producer inventory, credential and session invariants tested, and exact provider ordering. Activation requires compatible deployed clients and independently verified recovery. No source edits or runtime qualification here.

### 14.18 Outstanding decisions

Approved credential version, gateway forwarding proof, external issuer adoption and session persistence are open. No new runtime path, PR or freeze.


## Batch 396 — Protected sync credential mapping

### 14.1 Document identity

**Work package** Protected sync credential mapping · P2 and P6, prerequisite for P9

**Status and readiness** D2 candidate, proposed local design for review. Target D4.

**Source path** `rust/crates/platform/identity/src/claims.rs` · **Design path** `docs/architecture/book-access-and-navigation.md`

**Source revision** `0801fdb6807c99f985a6a8ace878cf9de42345c6` · **Git object** `c0f58670583816fc347bc4f043481436e6b6b823` · **Review** Relevant accounts token, JOSE/claims, API session and credential ingress code inspected at the pinned revision.

**Authority and responsible component** Identity owns credential verification and evidence construction. Tenancy owns current membership and the engine owns route admission.

The accepted repository ADRs govern this supplement. Proposed interfaces and test names below describe future work.

### 14.2 Purpose and scope

Define the proposed credential profile and its isolated post-verification mapping for sync v2. Keep the Batch 395 durable session decision separate from credential formatting. This is unclaimed local design under AGENTS.md section 8.

### 14.3 Existing implementation

The legacy accounts access token has compatibility permissions and no durable session claim. The SSO claims module verifies identity with its own issuer, audience and time policy and can normalize a trailing issuer slash. The JOSE layer and legacy account verifier have separate entry points. Their existing profiles do not establish the v2 protected sync binding.

### 14.4 Architectural design

Use a mutually exclusive protected profile: a verified JOSE header type of vimbai-sync-access+jwt, a dedicated configured issuer/audience/deployment profile and held algorithm/key configuration for that issuer. Reuse the approved identity JOSE mechanism after verifying integration requirements. Cryptographic profile and key custody remain D2. The mapper knows only a private verified header/payload view, trusted time and compiled identity profile. Public request values cannot construct that view.

### 14.5 Directory and file structure

`rust/crates/platform/identity/src/jose.rs` owns verified header and payload evidence. `claims.rs` owns exact typed mapping, while `accounts.rs` remains the legacy token source until the explicit migration. `rust/apps/api-server/src/identity.rs` composes sign-in. `rust/apps/api-server/src/tenancy_gate.rs` consumes evidence in the registered operation. Extend existing identity tests and HTTP integration tests.

### 14.6 File-level specifications

Proposed isolated interface: `map_verified_sync_claims(jwt: &VerifiedDuplicateFreeJwt, profile: &CompiledSyncCredentialProfile, now: TrustedUnixSeconds) -> Result<VerifiedSessionCredential, SyncClaimError>`. Profile supplies nonempty configured issuer, audience and deployment IDs plus a positive supported maximum lifetime in exact nonnegative i64 seconds. JWT view is already signature checked for this issuer/key profile and guarantees no duplicate members and complete byte consumption. Mapper does not own signing, parsing JSON, retrieving keys, or reading state.

### 14.7 Behavioural contracts

For the isolated mapper use the following ordered rules.

1. Match verified header typ byte for byte against vimbai-sync-access+jwt, otherwise WrongType.
2. Require a top-level object containing exactly iss, aud, deployment_id, sub, sid, session_epoch, iat and exp. Otherwise Shape.
3. Type-check the claims. Require iss, aud, deployment_id, sub, sid to be nonempty strings. Require session_epoch, iat and exp to be canonical unsigned decimal integer tokens within the nonnegative signed 64-bit range. Reject a minus sign (including -0), a fraction or an exponent. The verified view must preserve numeric token form for this check. Do not accept aud arrays for this profile. An invalid field yields Shape.
4. Compare issuer, audience, deployment in that order by exact UTF-8 bytes. Return IssuerMismatch, AudienceMismatch or DeploymentMismatch respectively. No trimming, case folding or URL alias normalization.
5. Require iat <= now and exp > iat. Require exp - iat <= configured max_lifetime, using exact arithmetic. Return InvalidWindow on any failure of this step.
6. Require now < exp, otherwise Expired. Construct private verified evidence with deployment, issuer, audience, actor from sub, session ID from sid, session epoch and signed expiry. Preserve bytes without normalization. The provider still verifies actual session state and the registered action.

No broad legacy decoding fallback is allowed on v2. Object member ordering carries no meaning. The signature verifier is responsible for rejecting unknown signing keys, disallowed algorithm and unsupported critical header data before this mapper.

### 14.8 Data contracts

Identifiers and scope are represented by validated exact strings, with caller-owned input size budgets. Interpret session_epoch as authorization epoch. Use signed iat and exp only for credential window checks. The local-store receipt key excludes credential issue time and session ID, while eligibility remains required on every replay. Device ownership comes from the separate provider evidence, with no claim supplied substitute.

### 14.9 Financial invariants

The protected credential binds identity only. Ledger posting and financial permissions remain domain actions verified from current authority. Reauthentication must never change historical sync receipts.

### 14.10 Error handling

Expose typed internal first-failure reasons and a masked authentication error. Temporary key or session authority failure must remain distinguishable from rejected credentials in internal evidence. Do not return signature validation diagnostics or echo claims.

### 14.11 Integration

Engine uses the protected route classifier, verifies the credential and requires durable session and policy facts from Batch 395. Match hosted, direct and local runtime behavior. The [sync package](book-sync-at-scale.md) owns forwarding and transport.

### 14.12 Migration

Lock the approved issuer identity, algorithms and key transitions with versioned configuration before rollout. Older signed sessions without new claims need reauthentication for the protected profile; no assumed migration into durable evidence. Keep legacy behavior on its separate admitted routes during the qualified compatibility period.

### 14.13 Security and privacy

Do not accept issuer or audience from an unverified provider hint. Algorithm configuration comes from checked profile selection, never a signer-controlled choice. Separate credential profiles, check exact audience and prevent wrong-purpose use. The proposed profile follows the defensive guidance in [RFC 8725 sections 3.1, 3.8, 3.9, 3.11 and 3.12](https://www.rfc-editor.org/rfc/rfc8725.html#section-3). Keep bearer data out of logs and command receipts.

### 14.14 Resource management

Admit bounded header/token sizes before decoding and use existing configured time and resource limits. The mapper handles a fixed claim list and performs bounded comparisons. Key/status unavailability fails closed.

### 14.15 Implementation sequence

1. Implement and verify the isolated mapping contract over controlled verified inputs.
2. Approve verifier, issuer and key rotation profiles and their refresh/reauthentication ownership.
3. Connect engine routing and provider session state, then qualify compatibility and rollout.

### 14.16 Verification

Plan profile_claims_reject_legacy_kind, audience_mismatch_after_valid_signature, duplicate_claim_refused_before_mapping, signed_expiry_is_exclusive and scoped_session_binding_recovers_original_receipt. Perform real signed tests for integration after approved implementation. Static cases are independent design evidence.

### 14.17 Acceptance criteria

The isolated shape/time/profile mapper is D4. Parser/verifier configuration, publication and activation remain D2. Product acceptance requires verified signed tokens, definitive live authorization and byte-for-byte legacy compatibility where declared.

### 14.18 Outstanding decisions

Key and issuer profile approval, local secret custody, external identity adoption and provider conformance are open. No implementation or PR.


### Protected sync claim mapping fixtures

Synthetic verified input uses header type `vimbai-sync-access+jwt`, issuer `issuer`, audience `sync-engine`, deployment `dep`, subject `actor`, session `session`, epoch 0, issue time 10 and expiry 30. The compiled profile agrees on scope, limits lifetime to 20 seconds and receives trusted time 20 unless the fixture changes it. Baseline success preserves the opaque identifiers, signed epoch and exclusive expiry.

| Fixture | Expected |
|---|---|
| Baseline and maximum lifetime equality | Verified evidence with exact values |
| Legacy type with missing claims | WrongType |
| Payload array | Shape |
| Missing session ID | Shape |
| Unknown member | Shape |
| Audience array | Shape |
| Empty subject | Shape |
| Boolean epoch | Shape |
| Decimal epoch | Shape |
| Negative zero epoch | Shape |
| Epoch beyond i64 | Shape |
| Maximum i64 epoch | Verified evidence with exact values |
| Issuer slash with audience mismatch | IssuerMismatch |
| Audience and deployment mismatch | AudienceMismatch |
| Deployment mismatch | DeploymentMismatch |
| Future issue time | InvalidWindow |
| Zero duration | InvalidWindow |
| Excess lifetime | InvalidWindow |
| Expiry equality | Expired |
| One second before expiry | Verified evidence with exact values |
| Exact opaque bytes | Verified evidence with exact values |

The reference model exercised the isolated typed mapping with synthetic decoded inputs and preserved numeric token forms. Signature validation, duplicate-member rejection, credential issuance, and live session lookup are integration tests to implement and execute separately.


## Batch 397 — First-party protected sync signature verification

### 14.1 Document identity

**Work package** First-party protected sync signature verification · P2 and P6 prerequisite for P9

**Status and readiness** D2 candidate, proposed local design for review. Target D4.

**Source path** `rust/crates/platform/identity/src/jose.rs` · **Design path** `docs/architecture/book-access-and-navigation.md`

**Source revision** `0801fdb6807c99f985a6a8ace878cf9de42345c6` · **Git object** `ee2298f11fb25eb60bf649dc46dd7f342d2236ae` · **Review** Complete JOSE implementation reviewed. Existing claims, provider verification and Cargo dependency integrations reviewed for this profile.

**Authority and responsible component** Identity owns evidence construction. Deployment key authority owns versioned signing and verification metadata.

The accepted repository ADRs govern this supplement. Proposed interfaces and test names below describe future work.

### 14.2 Purpose and scope

Define the first-party protected verifier for the Batch 396 mapper. External SSO retains its separately configured verifier. The runtime operation selects the deployment and credential profile before parsing; the token contributes no configuration. Local work package under AGENTS.md section 8.

### 14.3 Existing implementation

The present ParsedJwt builds a generic JSON Value and exposes parsed claims before proof. verify_token applies AlgPolicy and Jwks::select. This lookup supports omitted kid and first matching supplied kid. The existing Jwk EC path delegates to p256 after constructing an encoded point. Generic Value does not carry the exact numeric-token evidence Batch 396 requires. The first-party accounts issuer instead uses HS256 and no session ID. Existing SSO tests cover ES256, RS256, HS256 and failures under SSO policies.

### 14.4 Architectural design

Build a distinct first-party compact JWS verifier inside identity. Proposed initial profile ES256, subject to dependency, key custody and deployment approval. Verify using the existing p256 dependency and a prevalidated P-256 public key. Validate key shape at snapshot compile time, including exact 32-byte affine coordinates before conversion, valid point, signature use, and unique opaque key ID within the profile. Use a typed key rather than reconstructing a generic JWK on each request. RFC 8725 sections 3.1, 3.10, 3.11 and 3.12 support algorithm binding and distinct validation rules. RFC 7518 section 3.4 defines the 64-byte ES256 signature. Use the existing Batch 396 mapping and Batch 395 binding under this verification port.

### 14.5 Directory and file structure

Keep strict JWS verification in the existing jose.rs, mapper in claims.rs, clock source at runtime composition, and profile tests in identity tests.rs. Review Cargo.toml and the locked p256 and ecdsa dependencies for the released feature profile before enabling. The existing accounts.rs legacy issuer and claims.rs SSO entry points retain their compatibility paths. The Book sync consumer belongs to the API engine, with route and provider dependencies tracked in the sync architecture.

### 14.6 File-level specifications

Propose `verify_protected_sync(token: &str, profile: &CompiledSyncCredentialProfile, snapshot: &QualifiedVerificationSnapshot, now: TrustedUnixSeconds) -> Result<VerifiedProtectedCredential, ProtectedCredentialError>`. The private result wraps the Batch 396 mapped session evidence with validated profile ID, key ID, immutable validated public-key identity and snapshot revision for the live provider gate. The internal typed route provides profile identity. The snapshot corresponds to exactly the configured deployment and profile, is immutable, has a verified monotonic revision and bounded qualification interval, and provides keys indexed by exact kid. It contains only validated public verification data. Within jose.rs, a restricted constructor creates the verifier-to-mapper view after signature, strict header and payload scanning. It exposes only the typed header and validated JSON tokens, never raw bearer text to other modules.

### 14.7 Behavioural contracts

1. Enforce route budget before decoding. Read exactly three nonempty compact segments with canonical unpadded base64url. Keep the original encoded header, dot and payload as the signing input. Canonical encoding requires a decode/re-encode equality check or equivalent canonical bit validation.
2. Parse the protected header as a single JSON object with exactly alg, typ and kid, each a nonempty string. Compare decoded member names to detect duplicates and reject all unknown members. Require exact typ and configured alg. The key ID uses the configured byte budget and ASCII letters, digits, hyphen and underscore. Treat it as an opaque exact lookup key only.
3. Resolve only from the local qualified key snapshot. Check signature length and verify with the selected typed public key before decoding JSON claims. Stage the claim payload as bounded bytes. Parse exactly one complete UTF-8 JSON object with no repeated decoded names. Preserve numeric lexemes for Batch 396 and bound parser depth and allocations. Determine and reject unknown members through the mapper; the protected profile admits only five strings and three integer tokens.
4. Run the Batch 396 mapper, then require its verified issue time in the selected key's half-open issuance interval [issue_from, issue_until). Preserve issue time internally without changing receipt identity or exposing raw claims. Return verified evidence only after these checks.
5. Always require the existing current authorization transaction after verification, including key eligibility as described in the [sync supplement](book-sync-at-scale.md). Successful authentication alone grants no access.

### 14.8 Data contracts

Define the isolated resolver over a validated snapshot and bounded parsed header. Error precedence is WrongType, WrongAlgorithm, KeyAuthorityUnavailable (snapshot missing, unqualified, wrong configured identity, now before valid_from or at or after valid_until), UnknownKey, KeyRevoked, KeyRetired (now at or beyond verify_until), then Selected. Only published records eligible to verify are present, and lower or duplicate conflicting snapshot revisions are rejected during installation. A key has exact kid, validated public key, issue_from, optional exclusive issue_until, optional exclusive verify_until and irreversible revocation. Absent retirement bounds exist only for eligible staged or active keys. The isolated resolver does not check claims or interpret a signature. End-to-end verification separately checks issue_from and issue_until against signed iat. Revoked IDs remain tombstones for the profile lifetime. Reuse of key IDs is forbidden.

### 14.9 Financial invariants

No role, entitlement, Book, amount or ledger ordering is supplied by signature verification. Key rotation, authority loss and reauthentication cannot alter financial evidence or stable receipt identity.

### 14.10 Error handling

Map malformed, unknown or rejected credentials to the registered masked authentication result. A missing qualified snapshot or unavailable required key authority is a typed unavailable result. Do not fetch a key or contact a network service in response to an unknown ID. Operating evidence records outcome class, profile revision and correlation identifier with no bearer, payload or caller-controlled kid. Fresh authenticated snapshot publication can restore availability. The public behavior on budget exhaustion follows the registered transport contract.

### 14.11 Integration

Deploy a provisioned first-party profile before route activation. In hosted and sovereign-local deployments the issuer may use different approved key custody providers behind a signing interface. The verifier requires public metadata only. Load and validate new snapshots before atomic publication. Preserve the most recent accepted revision across restart or acquire a current authoritative snapshot before activation. In-flight work with earlier evidence is subject to the live revocation fence. The existing external SSO adapter does not supply this key context.

### 14.12 Migration

First publish the future verification key and qualify all eligible serving replicas. Then enable issuance at its approved issue_from. Close issuance for the old key with a fenced signing configuration before retiring its verification key. In normal rotation, verify_until must be at least issue_until plus the greatest lifetime actually usable by that key (checked addition). A compromise bypasses this overlap: publish revocation to the live fence and stop signing. Recovery may publish a higher revision, never resurrect a revoked ID or reopen an earlier issuance cutoff. Restore cannot roll authority back. Fail closed when a durable high-water mark or current authoritative proof cannot be established.

### 14.13 Security and privacy

First-party key replicas may host public keys. Keep private material in the approved deployment-owned signer, protected under its own capability and budget. Disallow JOSE key discovery headers and compression. Project duplicate names by decoded name before any map collapse. Avoid using signature bytes as the command or receipt identifier. Use audited cryptographic library primitives and avoid unsafe Rust in owned code. References: [RFC 8725](https://www.rfc-editor.org/rfc/rfc8725.html#section-3), [RFC 7518](https://www.rfc-editor.org/rfc/rfc7518.html#section-3.4).

### 14.14 Resource management

Apply configurable compact-token, segment and decoded-string byte budgets. The fixed field count and 64-byte ES256 signature are protocol shape, not deployment limits. Bound concurrent verification and queued snapshot publication with existing runtime governance. Cache only validated public keys and snapshots. Charge denied inputs to the relevant ingress budget before expensive verification.

### 14.15 Implementation sequence

1. Validate dependency and profile requirements and implement the pure resolver with deterministic boundary fixtures.
2. Implement strict bounded parsing, signature integration and handoff to the Batch 396 mapper.
3. Verify rotation, uniform errors and fixed-key behavior in product tests.
4. Connect the issuer and live eligibility gate before route activation.

### 14.16 Verification

Plan protected_resolver_scope_isolation, protected_compact_consumes_exactly_three_segments, protected_unique_decoded_keys, protected_es256_signature_verifies_original_bytes, protected_claim_preserves_integer_token_form and protected_key_id_never_triggers_fetch. Add property tests for snapshot monotonicity and parsing budgets. Use generated test-only keys and independent fixtures for signed conformance. Reference checks in this batch exercise resolver policy only.

### 14.17 Acceptance criteria

The pure resolver over a prevalidated snapshot is D4. Full D4 requires approved signer, profile revision and authority lifecycle plus a complete parser-to-authority contract. Implementation acceptance requires executed strict parser, signature and SSO regression tests. Activation requires operational verification of snapshot recovery, revocation and scoped authorization in supported runtimes.

### 14.18 Outstanding decisions

ES256 approval, dependency verification, hardware or local custody qualification, rollback-safe authority publication and runtime conformance remain open. No freeze or PR.


### Protected key resolution fixtures

The input is an already parsed, bounded header and a prevalidated snapshot expected to cover deployment `dep` and profile `protected`. The example profile expects ES256 and type `vimbai-sync-access+jwt`. Its snapshot is qualified for timestamps [10,50). It contains `new` with no verification cutoff, `old` with cutoff 30 and `revoked` with cutoff 30 and a durable revocation marker. Default time is 20.

| Fixture | Expected |
|---|---|
| Published key | Selected |
| Other type and algorithm, no snapshot | WrongType |
| Other algorithm and no snapshot | WrongAlgorithm |
| Absent snapshot | KeyAuthorityUnavailable |
| Other deployment | KeyAuthorityUnavailable |
| Other profile | KeyAuthorityUnavailable |
| Unqualified snapshot | KeyAuthorityUnavailable |
| One second before snapshot validity | KeyAuthorityUnavailable |
| Snapshot valid_from equality | Selected |
| Snapshot valid_until equality | KeyAuthorityUnavailable |
| Missing key | UnknownKey |
| Key ID case mismatch | UnknownKey |
| Old key in overlap | Selected |
| Old key cutoff equality | KeyRetired |
| Revoked before cutoff | KeyRevoked |
| Revoked at cutoff | KeyRevoked |

These fixtures exercised the resolver decision only. They did not verify a product signature, classify a live key, or execute issuance.
