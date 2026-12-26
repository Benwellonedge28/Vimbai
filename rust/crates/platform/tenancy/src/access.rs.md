# access.rs

**Contract:** TRUST5-118 · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust subject](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/platform/tenancy/src/access.rs) · [Governing master](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/platform/tenancy/TENANCY-DESIGN.md).

This is an additive Safe Rust design companion. Source path existence is verified; proposed behavior is not a claim that every behavior exists in that source. Preserve existing exported API and semantics unless migration and equivalent fixtures are approved. Avoid unsafe code and qualify dependencies separately.

## Behavior

Resolve relationship facts and exact revision bound to actor, tenant, Book and declared purpose; decision ownership stays with Security.

## Boundary

Tenancy owns scoped lifecycle and membership, not access policy or legal/economic ownership.

## Failure

MembershipContextUnverified blocks issuing a positive fact.

## Acceptance fixture TRUST5-118-A1

Known principal removed before qualification; prior membership proof no longer qualifies a protected effect.

Record exact input revisions and independently observed before/after owner state. Without executed evidence, keep this fixture NotRun.


## Batch 105 readiness rider: Preserve authoritative membership path

[Review scope](../../../../../review/BATCH-105-MIGRATION-ACTIVATION-PACKET.md). Existing design and scoped repository observations reconciled in this migration and activation packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `22d3f9c9327ecea110089c7b9fb6470b831da5af`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Tenancy owns membership and scope; authorization consumers use current proof.

**Typed input and preconditions:** BookId, optional OrganizationId, ActorId, MembershipCut and current epochs..

**Required result:** For pinned compatible paths use active organization membership on attached Books, direct active Book membership only when unattached; require new authority proof after migration.

**Failure/no-effect boundary:** No fallback from inactive organization membership to stale direct grant.

**Acceptance cases (NotRun):**

- B105-14-A: Attached Book and active eligible organization membership retains its qualifying membership route.
- B105-14-B: Attached Book with inactive organization membership and active direct membership is refused on that path.


## Protected Book membership provenance at action admission

### Ownership

This file owns which current membership supplies organisation-scoped Book rights.

### Does not own

This file does not own authenticating the user, making Security decision or granting ledger rights.

### Invariants

Preserve ordinary legacy Book membership behavior. Protected organisation Book action requires membership under the current attached organisation and exact actor, Book and required action. Revocation or affiliation change between resolution and owner apply invalidates the authorization snapshot; personal Book compatibility is separate and never imported into an organisation scope.

### Integration

~~~text
Current membership and Book affiliation revision
   ↓
Protected Book membership provenance at action admission
   ↓
Protected action admission and authorized reads
~~~

### Scalability

Cache only scoped decision references with explicit invalidation, not membership as a permanent access token.

### Determinism

Bind current affiliation, membership and actor IDs to action and cutoff.

### Resource safety

Refuse fresh disclosure after revocation; protect existence on scope mismatch.

### Errors

MembershipUnverified, MembershipChanged, ProtectedScopeDenied.

### Serialization

Book/tenant/membership IDs, typed access provenance and referenced observed revisions.

### Testing

**Proposed; NotRun.** Revoked organisation member retains a legacy active Book row. Ordinary compatibility does not enable protected posting, read or recovery under the old membership.

---

## Reconciled contract: Canonical membership resolution

> Merged unchanged from the former design overlay. It names no source revision, so check its statements about existing behaviour against the current code first. Its requirements add to those above. If the two disagree, a binding ADR decides; without one, record the conflict before implementing.



## Canonical membership resolution

### 14.1 Document identity

**Work package** Canonical membership resolution · P2 and P9

**Status and readiness** D2 candidate, proposed local design for review. Target D4.

**Source path** `rust/crates/platform/tenancy/src/access.rs` · **Design path** `rust/crates/platform/tenancy/src/access.rs.md`

**Source revision** `0801fdb6807c99f985a6a8ace878cf9de42345c6` · **Git object** `dd2a91cec3a8bfc69c4e868f5418ccfe9011bc51` · **Review** Complete source reviewed

**Authority and responsible component** Tenancy platform. ADR-010 owns the membership rule and organisation lifecycle. ADR-007 owns persistence.

The accepted repository ADRs govern this supplement. Proposed interfaces and test names below describe future work.

### 14.2 Purpose and scope

Resolve one qualified Book and one authenticated actor into scoped membership evidence. Own membership precedence and evidence. The action policy owns permission checks.

### 14.3 Existing implementation

`allows` loads the Book through `sync::book_of`. An active organisation member wins; otherwise it tries `sync::membership_for` even on an organisation Book. `Access::may_configure` and `may_write` use role lists. `membership_check` rereads the Book to project tier. Current tests cover active organisation and standalone memberships, absence and projection. `docs/domains/organisations.md` documents the fallback as existing behavior.

### 14.4 Architectural design

Implement ADR-010's two disjoint membership namespaces as the target model. Keep the observed compatibility difference visible until policy decision and approved migration. Resolve Book ownership, membership, tier and revisions from one consistent data view. Return access evidence for downstream permissions and commit-time checks.

### 14.5 Directory and file structure

`access.rs` defines read-only resolution. `organisation.rs` validates organisation membership state and attachment. Offline sync currently supplies Book/standalone read helpers and owns device workflow. Router/gateway boundaries supply authenticated actor and request scope.

### 14.6 File-level specifications

Proposed `resolve(view: &dyn ScopedMembershipView, actor: &AuthenticatedSubject, book: &BookId) -> Result<MembershipEvidence, AccessError>`. The evidence includes deployment, subject, Book, optional organisation, role, via, observed Book/membership revisions and tier. Construction is internal. A compatible `membership_check` projects verified evidence through the endpoint schema.

### 14.7 Behavioural contracts

Read qualified Book, fail on missing or malformed authority. If it names an organisation, require active membership in that organisation, with a recognized organisation role. If it is explicitly standalone, require active membership in the Book, with a recognized Book role. Reject ambiguous/duplicate evidence. Use one observed revision set and carry it forward into receipt lookup and commit authorization. No implicit change to deployed fallback occurs from writing this contract.

### 14.8 Data contracts

Use typed standalone and attached variants. The empty organisation ID maps to standalone only under verified legacy schema. Compound keys retain separately validated identifiers. Each evidence record includes a source revision and avoids reusing membership text from transport.

### 14.9 Financial invariants

Membership evidence is a prerequisite for posting. It is evaluated before baseline RBAC, ABAC, period, journal and storage checks. Stale scope or membership causes conflict/refusal before mutation.

### 14.10 Error handling

Missing Book, nonmember, malformed row, ambiguous membership and unavailable snapshot are distinct internally. Preserve approved endpoint 404/403 semantics. Corruption and availability errors must never become a successful fallback.

### 14.11 Integration

Actual callers include API tenancy gate and `get_book_membership`, gateway lookup indirectly, and attached offline paths that currently use separate `sync::member_of` checks. Review the latter and migrate to one authority without cyclic dependencies. The wire view and caches may never extend the evidence expiry.

### 14.12 Migration

Diff active organisation Book members against legacy Book membership in a consistent snapshot. Produce protected, per-Book impact evidence and owner-approved membership transitions. Preserve obsolete memberships for audit. Persist generation change and invalidate affected cache/delegation state atomically on cutover.

### 14.13 Security and privacy

Verify actor, canonical scope and exact Book path binding before reads. Restrict internal membership projection to authorized services or subject. Do not reveal foreign organisation existence through role/tier. Treat stale disconnected membership according to signed delegation expiry and revocation watermark.

### 14.14 Resource management

Prefer indexed singleton lookups under a bounded read snapshot. No scans or fallback chains. Admission budget covers backend time and scope-resource use.

### 14.15 Implementation sequence

Pin membership ownership and approve cutover → implement scoped reader and types → update API/gateway and offline callers → enforce commit fencing and demonstrate hosted/local parity.

### 14.16 Verification

Plan `standalone_book_uses_only_book_membership`, `attached_book_uses_only_org_membership`, `owner_change_invalidates_cached_evidence`, `duplicate_memberships_fail_closed`, and `tier_and_role_share_snapshot`. Verify local and hosted callers through normal authenticated routes and actual SQL adapters.

### 14.17 Acceptance criteria

D4 requires accepted compatibility/cutover decision, final scoped snapshot contract and reconciled offline consumers. Implementation acceptance requires identical membership decisions in both runtimes and no protected effects on denied or stale revisions.

### 14.18 Outstanding decisions

ADR-010 and current fallback conflict. Maintain ADR-010 as target authority. A compatibility exception requires an approved amendment. No runtime tests or freeze.


### Batch 388 — Approved membership precedence

#### 14.1 Document identity

**Work package** Approved membership precedence · P2 and P9

**Status and readiness** D4 implementation-ready, isolated membership selector, proposed local design for review. Target D4.

**Source path** `rust/crates/platform/tenancy/src/access.rs` · **Design path** `rust/crates/platform/tenancy/src/access.rs.md`

**Source revision** `0801fdb6807c99f985a6a8ace878cf9de42345c6` · **Git object** `dd2a91cec3a8bfc69c4e868f5418ccfe9011bc51` · **Review** Complete source reviewed, with API, offline and contract consumers located.

**Authority and responsible component** Tenancy owns membership and Book lifecycle. ADR-010 and the owner confirmation on 2 December 2026 establish membership and attachment policy.

The accepted repository ADRs govern this supplement. Proposed interfaces and test names below describe future work.

#### 14.2 Purpose and scope

Implement the owner-confirmed two-namespace membership selection. Operate on decoded evidence from one snapshot. Provider construction and runtime cutover are separately specified.

#### 14.3 Existing implementation

Current `allows` prefers active organisation membership, then falls back to per-Book membership. Existing affected callers include API tenancy gate, API membership handler, and offline flows with separate lookup helpers.

#### 14.4 Architectural design

Add a pure selector in `access.rs`. The storage-backed adapter obtains the Book ownership and the matching member record from an authoritative snapshot. Preserve authoritative roles and scope evidence. No legacy fallback in the new selector.

#### 14.5 Directory and file structure

The selector lives in `access.rs`. Organisation mutation/migration rules remain in `organisation.rs`. API and offline callers adopt the selector after qualification.

#### 14.6 File-level specifications

Propose `select_membership(ownership: &BookOwnership, evidence: &MatchingMembership) -> Result<AccessRole, MembershipSelectorError>`. `BookOwnership` has Standalone(BookId) and Attached(BookId, OrganisationId). Evidence holds Missing, or a single typed membership with scope, validated status and role. Upstream duplicate/malformed rows produce InvalidEvidence before selector use. The evidence carries a verified subject and matches the member being evaluated.

#### 14.7 Behavioural contracts

For attached Book, accept only active membership of the identical organisation. For standalone Book, accept only active membership of the identical Book. Return NoMembership for missing, inactive or wrong namespace. Return InvalidEvidence for invalid role or invalid state. Organisation roles are owner/admin/member. Standalone roles are owner/admin/treasurer/bookkeeper/viewer/auditor. Tenant scoping supplies Book and subject identity, and a separate action gate interprets roles. An attached Book references one organisation and no standalone evidence is queried after cutover. As a defensive boundary, standalone evidence presented for an attached Book never passes.

#### 14.8 Data contracts

Use scope, typed identifiers and a typed role. The pure result contains correct namespace-specific role and no privilege assertion. No implicit aliases or invalid legacy coercion. Decoders reconcile legacy storage values under revisioned adapter rules.

#### 14.9 Financial invariants

The selector establishes membership evidence only. Domain and storage must separately check permission for current posting, resource and scope revision.

#### 14.10 Error handling

NoMembership is an internal refusal. Preserve established outward status mapping for the versioned endpoints. InvalidEvidence fails closed and is redacted. Missing Book is classified upstream.

#### 14.11 Integration

Use one pinned source of Book and member rows per lookup. Wire current hosted, local and sync paths to the new selector under the corresponding gate integration. Commit-time comparisons depend on separate storage contract.

#### 14.12 Migration

Before production cutover build a complete affected-access diff. Inform or obtain approval through existing governed workflow for each required organisation membership; do not auto-enroll from legacy Book rows. A former Book-only member of an attached Book loses that access at cutover. Retain prior memberships as historical evidence. Advance membership/security revision and invalidate cached authority for changed Books. Preserve standalone behavior.

#### 14.13 Security and privacy

Wrong scope, unknown role or stale evidence establishes no access. Keep subject/tenant details out of unauthorized responses. Local authority must use valid signed delegations and current revocation policy.

#### 14.14 Resource management

Pure selection takes a fixed shape and constant selection work over validated identifiers. Backing lookups and migration scans use governed budgets.

#### 14.15 Implementation sequence

Land selector and exhaustive cases → implement scoped evidence adapter → complete access diff and approved migration → integrate, observe and cut over affected consumers.

#### 14.16 Verification

Plan attached_book_denies_standalone_owner, attached_book_accepts_only_active_same_org, standalone_accepts_only_active_same_book, unknown_role_is_invalid, and scoped_receipt_rechecks_membership_revision. Exhaustively test ownership × evidence kind × equality × status × role.

#### 14.17 Acceptance criteria

The pure selector is ready to implement. It requires no new dependencies or migration to add it beside legacy callers. A production switch requires qualified evidence adapters, migration review and hosted/local/sync conformance.

#### 14.18 Outstanding decisions

Membership precedence is resolved. Reader integration and deployment evidence remain separate prerequisites. No tests or freeze executed.
