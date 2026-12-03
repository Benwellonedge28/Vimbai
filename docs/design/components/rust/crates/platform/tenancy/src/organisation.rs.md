

# Organisation and Book lifecycle transactions

## 14.1 Document identity

**Work package** Organisation and Book lifecycle transactions · P2 and P9

**Status and readiness** D2 candidate, proposed local design for review. Target D4.

**Source path** `rust/crates/platform/tenancy/src/organisation.rs` · **Design path** `docs/design/components/rust/crates/platform/tenancy/src/organisation.rs.md`

**Source revision** `0801fdb6807c99f985a6a8ace878cf9de42345c6` · **Git object** `b3bdfa0d0412ef31ab5d9914d82a2413de7ee91b` · **Review** Complete source reviewed

**Authority and responsible component** Tenancy platform. ADR-010 owns the membership rule and organisation lifecycle. ADR-007 owns persistence.

The accepted repository ADRs govern this supplement. Proposed interfaces and test names below describe future work.

## 14.2 Purpose and scope

Own organisation record lifecycle, membership administration, last-owner protection and Book attachment decision. Store persists scoped state and immutable evidence, and identity resolves verified subjects.

## 14.3 Existing implementation

`create` inserts an organisation then grants owner separately. `grant` reads and updates by a concatenated membership key. `free_slug` scans at most 2,000 rows and tries suffixes less than 500. `add_member` counts owners before the separate write. `attach_book` checks org administrator and Book owner before update. `detach_book` validates those roles and ownership, then clears organisation_id. Identity endpoints append best-effort audit after these writes. Inline and HTTP tests preserve detach. ADR-010 expressly excludes it.

## 14.4 Architectural design

Use independently scoped lifecycle commands with atomic state, membership, outbox, security revision and receipt. Enforce at least one active owner in the transaction. Treat attachment as a transition from explicitly standalone to one destination. Existing attach/detach route behavior is evidence for migration and authority review.

## 14.5 Directory and file structure

`organisation.rs` owns command semantics and projections; storage implements canonical receipt and conditional revisions. API identity maps current routes and legacy DTOs. Offline sync supplies Book state until the storage-neutral membership projection is defined.

## 14.6 File-level specifications

Proposed `create(actor, name, settings, operation) -> Receipt<OrganisationView>`, `set_member_role(actor, org, member, role, expected, operation) -> Receipt<MemberView>`, and `attach(actor, book, org, expected_book, expected_org, operation) -> Receipt<BookView>`. Each command receives typed scopes and private authorization. Remove use of unrestricted externally callable grant when migrated.

## 14.7 Behavioural contracts

Allocate org ID through approved identity source. Claim unique slug under deployment-scoped constraint before publishing. Insert org, initial owner and audit in the same transaction. For role changes, serialize updates against org revision or fenced owner state, revalidate actor, enforce known role and owner count, and commit one revision. For attach, verify standalone Book and both authorities in one write fence. Refuse an implicit transfer from another organisation. Keep detachment pending governance.

## 14.8 Data contracts

Persist typed `MembershipKey(deployment, org, subject)`; imported concatenated key is an alias only. Active owner count derives from committed typed memberships. Slug and display name remain separate. Preserve existing slug_of normalization for future v1 aliases. Tail allocation checks uniqueness under a bounded retry policy and never imposes a name-count ceiling.

## 14.9 Financial invariants

Attachment can change who reaches financial records. Preserve Book IDs, record ownership evidence, journal hashes and balances. Membership changes do not modify ordered ledger state. Consumers must revalidate scope revision before posting.

## 14.10 Error handling

Map duplicate slug candidate to checked retry, stale revision and last-owner attempts to conflict, invalid shape to validation, and missing/foreign organisation to approved masked response. Receipt lookup handles uncertain acknowledgement; partial org creation is forbidden.

## 14.11 Integration

Actual API consumers are `create_organization`, `add_organization_member`, `list_organizations`, `list_organization_members`, `list_organization_books`, `move_book_into_organization` and `take_book_out_of_organization`. Migrate together with `access::allows`, offline sync and storage view. Keep event/audit role separate from HTTP read projection.

## 14.12 Migration

Inventory orphan organisations, duplicate slugs, ambiguous keys and actual owner/access sets before migration. Preserve accepted IDs and history. Use isolated repair approval and dry-run diffs. Verify output against original and publish a generation only after complete validation.

## 14.13 Security and privacy

Scope membership, list/projection and policy management separately. Authorize changes against current revision and restrict maximum delegated rank according to approved policy. Audit membership transitions and protect participant data. No disconnected detach or authority bypass.

## 14.14 Resource management

Stream listing using indexed keyset pagination and explicit row/byte budgets. Add bounded slug conflict backoff. Current name scan/cap is legacy behavior. Owner invariant queries use exact, scoped state rather than sampled rows.

## 14.15 Implementation sequence

Resolve lifecycle and role decisions → finish storage transaction interface → implement atomic create and membership changes → migrate approved attachment behavior and clients → verify restart, concurrency and isolation.

## 14.16 Verification

Plan `create_never_leaves_ownerless_organisation`, `same_name_concurrent_create_gets_distinct_slugs`, `two_concurrent_demotions_preserve_owner`, `attach_compares_both_authority_revisions`, and `another_tenant_cannot_move_existing_book`. Rehearse migration with duplicate/orphan inputs and secure recovery.

## 14.17 Acceptance criteria

D4 requires settled detach and transfer authority, role grant envelope and concrete storage transaction implementation dependency. Acceptance requires no partial state or authority leakage under concurrency and complete migration evidence.

## 14.18 Outstanding decisions

Decide whether the shipped detach feature is retired under ADR-010 or governed by an accepted amendment. Owner-delegation and offline cutover remain open. No runtime tests or freeze.


## Batch 388 — Approved retirement of Book detachment

### 14.1 Document identity

**Work package** Approved retirement of Book detachment · P2 and P9

**Status and readiness** D2 candidate, proposed local design for review. Target D4.

**Source path** `rust/crates/platform/tenancy/src/organisation.rs` · **Design path** `docs/design/components/rust/crates/platform/tenancy/src/organisation.rs.md`

**Source revision** `0801fdb6807c99f985a6a8ace878cf9de42345c6` · **Git object** `b3bdfa0d0412ef31ab5d9914d82a2413de7ee91b` · **Review** Complete source reviewed, with API, offline and contract consumers located.

**Authority and responsible component** Tenancy owns membership and Book lifecycle. ADR-010 and the owner confirmation on 2 December 2026 establish membership and attachment policy.

The accepted repository ADRs govern this supplement. Proposed interfaces and test names below describe future work.

### 14.2 Purpose and scope

Retire the shipped detach operation in line with ADR-010, as confirmed by the owner. Preserve existing organisation and standalone Book records.

### 14.3 Existing implementation

`detach_book` is implemented and its identity API DELETE route has success-path tests. It clears the owning organisation after checking current ownership. The owner has approved retiring this operation.

### 14.4 Architectural design

Keep attachment one-way. Retire the detach handler and its user-facing affordances after compatibility discovery. Preserve historical entries for earlier detach operations. No public or internal substitute detach mutation is authorized by this decision.

### 14.5 Directory and file structure

`organisation.rs` owns the domain operation. API `identity.rs` owns registered DELETE route. Client and API discovery are required before the rollout. Recovery remains separately authorized and scoped.

### 14.6 File-level specifications

Keep typed attach and its two independent checks: eligible administrator of destination, and verified owner of the standalone Book. Remove detach export and wiring after confirming no supported caller requires it. Denial after retirement follows the existing unregistered-route projection.

### 14.7 Behavioural contracts

Batch out the change per version. A Book with no current organisation stays standalone. Existing attached Books remain attached. Newly approved attach transitions from standalone to exactly one destination. A Book cannot be transferred to a different organisation through attach; an identical retry resolves the original receipt.

### 14.8 Data contracts

Preserve Book and account IDs, attachment authority and historical audit. Do not infer missing owners from timestamps. Keep existing authorizations versioned and the distinction between historical detached state and new allowed operations.

### 14.9 Financial invariants

Removal changes capability exposure only. Document that historical events remain auditable and no ledger data is rewritten. Attach stays fenced with financial storage authority.

### 14.10 Error handling

Unregistered detach returns the standard not-found response. Reject attempted replacement through generic update and report scope conflicts privately. No state writes on rejected operation.

### 14.11 Integration

Find UI/automation/API references to detach and remove them in the planned compatibility window. Align the generated route and HTTP test matrix, Go/local gateway behavior and offline authorizations.

### 14.12 Migration

Scan actual attached Books and prior detach evidence. Preserve their recorded current state and audit. Confirm legacy consumers can tolerate removal before deployment. Keep maintenance recovery governed separately.

### 14.13 Security and privacy

Only approved authorities can attach. Block indirect ownership rewrites and stale grants. Audit qualified ownership changes and redact foreign tenant information.

### 14.14 Resource management

Use indexed scans and authenticated pagination for migration. No timing-dependent or list-capped lifecycle authority.

### 14.15 Implementation sequence

Inventory all consumers → approve compatibility exit and notice window → retire route and frontend controls → enforce typed write fence → review state and verify deployment.

### 14.16 Verification

Plan retired_detach_route_cannot_change_book, historical_detach_is_preserved, attach_rejects_already_attached_foreign_book, and generic_update_cannot_change_org_owner. Cover direct hosted/local calls.

### 14.17 Acceptance criteria

Policy is decided. D4 for the whole file still requires verified call sites, exact compatibility window and storage transaction integration. Acceptance requires no detach effect after cutover and unchanged historical records.

### 14.18 Outstanding decisions

Open implementation-readiness work is compatibility discovery, cutover approval and provider fencing. No tests or freeze.
