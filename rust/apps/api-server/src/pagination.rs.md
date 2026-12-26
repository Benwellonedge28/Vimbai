# pagination.rs design contract

**Contract:** TRUST8-012 · **Owner lane:** API server · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/src/pagination.rs). Pinned source sampled (5fc9d7e5d4875bfe90bd657102c41b4be2556cea). Opening lines sampled from the pinned API source or test. Coverage and behavior below are proposed, not runtime claims.

## Owned behavior

Bind opaque token to current authorization, exact cut, query shape and stable order; fail explicit on invalid or expired tokens.

## Boundary and compatibility

The API enforces public versus protected routing and delegates current identity, scope, effect and storage decisions to the owning components. Acceptance means route behavior, not production verification. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

PageCursorMismatch refuses without widening or silently updating cut. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST8-012-A1

Apply old token under different Book or changed filter; no query data. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Batch 109 readiness rider: Preserve cursor/array compatibility and explicit coverage

[Review scope](../../../../review/BATCH-109-GATEWAY-ENGINE-PACKET.md). Existing design and scoped repository observations reconciled in this gateway and engine packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `5fc9d7e5d4875bfe90bd657102c41b4be2556cea`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** API collection adapter and storage snapshot owner

**Typed input and preconditions:** BookScope, filter/ordering revisions, expected cut, position cursor, output media profile and budget; pinned opts into envelope and supports NDJSON..

**Required result:** Keep existing array and envelope wire surfaces; new protected read uses scoped versioned cursor and one cut for snapshot-dependent reports, with explicit partial or complete read.

**Failure/no-effect boundary:** No complete snapshot inferred from number of streamed lines or cursor presence. No silent scope changes across page requests.

**Acceptance cases (NotRun):**

- B109-02-A: Existing unpaged caller retains array behavior; typed client gets separately requested envelope.
- B109-02-B: Changing Book or expected snapshot between pages rejects qualified merge and yields no false completeness.


## API cursor version and scope-bound continuation

### Ownership

This file owns HTTP pagination shape and continuation admission.

### Does not own

This file does not own data store snapshot ownership, Book grants or numeric coercion.

### Invariants

Retain legacy opt-in cursor behavior and plain arrays. Qualified pagination binds continuation to the authenticated Book, exact filter/order and snapshot generation, checks live visibility, and refuses incompatible legacy cursors rather than silently restarting. Streaming and envelope modes share exact value serialization and coverage semantics.

### Integration

~~~text
Authorized collection query and accepted storage cursor
   ↓
API cursor version and scope-bound continuation
   ↓
HTTP envelope and streaming clients
~~~

### Scalability

Bound per-page I/O with explicit continuation; partial stream cannot claim exhaustion.

### Determinism

Pin forward position, ordered filter and generation, not offset alone.

### Resource safety

Use opaque scoped cursors, protect metadata upon denial and avoid converting Money to float.

### Errors

CursorScopeChanged, CursorEditionUnsupported, SnapshotExpired.

### Serialization

Versioned cursor and snapshot, covered-through token and exact decimal-string values.

### Testing

**Proposed; NotRun.** Read a long exact amount unchanged, then change Book scope. The prior continuation is refused without exposing any record or total.


## Canonical future module surface reconciliation (NotRun)

The planned companion `rust/apps/api-server/src/pagination/mod.rs.md` is reconciled here, retaining the pinned active flat implementation only. The direct planned child descriptors are `cursors/mod.rs`, `pagination_policy.rs`, `pagination_request.rs`, `pagination_response.rs`, `strategies/mod.rs`, `verification/mod.rs`. The nested root is not created. Preserve existing public interface and compatibility until separately qualified migration.

### Ownership

This file owns the pagination module surface contract for Api Server `pagination`. The planned target `src/pagination/mod.rs` appears in the [pinned master](../API-SERVER-DESIGN.md) at source line 3491.

### Does not own

This file does not own Book rights, business rules, ledger posting, Accounting recognition, payment execution, credentials or arbitrary remote operations. It binds approved typed API inputs and outcomes only.

### Invariants

API preserves exact supplied values and distinguishes omission, null, zero and invalid. Cursor, cache or delivery status may not widen current access. Expose only mapped local interfaces: `cursors/`, `pagination_policy.rs`, `pagination_request.rs`, `pagination_response.rs`, `strategies/`, `verification/`. Imports perform no work and confer no authority. Keep the [existing flat module](pagination.rs) as the only root until a compatibility-tested atomic move; preserve its public imports and legacy response semantics.

### Integration

```text
typed request envelope and authorized owner query response
   ↓
pagination module surface
   ↓
read projection and controlled client continuation
```

Preserve original scoped source and exact evidence; received, staged, admitted, applied and independently posted are distinct.

### Scalability

No semantic limit is imposed on eligible pagination module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

### Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

### Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

### Errors

Return `InvalidEnvelope`, `CursorScopeMismatch`, `BudgetExceeded`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

### Serialization

Version `schema_edition`, `scope_ref`, `projection_revision`, `presence_kind`, `cursor_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

### Testing

Apply [A03](../API-SERVER-ACCEPTANCE-175.md#a03) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.


### Distinct planned acceptance A03 (NotRun)

Given six inert interface descriptions, with a supplied empty page record explicitly incomplete and its independently supplied continuation reference present, preserve all six descriptions and the incomplete marker. The canonical flat module remains active; there is no query, continuation execution, data read or new root.


<!-- Proposed façade reconciliation; predecessor bytes preserved. -->

# Ownership

This file owns the documentary mapping of the current flat module `rust/apps/api-server/src/pagination.rs` to the master-planned future façade `rust/apps/api-server/src/pagination/mod.rs` (master `rust/apps/api-server/API-SERVER-DESIGN.md:3491`). The current flat module remains the single active implementation. Current source SHA-256: `a6c16cee0ff629120f416b4501ca738e652c5dbe6c1cd0743c2dbbbaf448beee`, predecessor design SHA-256: `270367a953e1c35f69a9bc97d59f4359e843bd9b84ea1a0ca1df70d6bb6a3d76`. The current owner contract describes: Bind opaque token to current authorization, exact cut, query shape and stable order; fail explicit on invalid or expired tokens.

The future façade is specified here in place, rather than adding a duplicate `mod.rs.md` beside active flat source. Exact master direct-child design closure: 3 of 3 paths present, inspected and hashed below. This is a proposed migration façade contract, not permission to move source or release runtime behavior.

# Does not own

This file does not own an additional implementation of the module, actual migration or authority change. Preserve the existing owner and all established cross-crate boundaries. Detailed semantics remain in the current flat contract and linked child contracts; the façade coordinates names and stable interface compatibility only.

# Invariants

- One active Rust module path for the existing family. Do not register both flat `pagination.rs` and nested `mod.rs` as competing modules; code remains unchanged until the actual implementation migration has its own review and tests.
- Baseline source anchors (observed public or crate-visible declarations, not an assertion of exhaustive call-site compatibility): `MAX_PAGE` (L40), `DEFAULT_PAGE` (L43), `guard` (L117).
- Every required direct child is explicitly accounted for. Parent routing may only expose reviewed child interfaces and must preserve existing exported meanings and record identities. A child document's presence is not evidence of execution.

# Integration

```text
existing callers and authoritative owner inputs
    ↓
pagination flat-to-planned façade mapping
    ↓
reviewed future child contracts and unchanged owner outputs
```

Exact planned direct children, under the eventual implementation directory:

- [`pagination_request.rs.md`](pagination/pagination_request.rs.md) (SHA-256 `891173605a8822a345d4c98de94e30127a3d10a9449155afe0acbd778ec4be57`).
- [`pagination_policy.rs.md`](pagination/pagination_policy.rs.md) (SHA-256 `bfec1b6076cc4b4bc0f7539f8e6910a727b40d4abaf0fea3f355eb7cc64ffe5b`).
- [`pagination_response.rs.md`](pagination/pagination_response.rs.md) (SHA-256 `e09303ce96edeef47eb0909b9914b008a72132fe14bd86c7afcd7be6a9fdd6c4`).

# Scalability

No semantic limit is imposed on valid module records or calls by this façade mapping. Existing observed physical budgets remain compatibility evidence rather than new semantic requirements; configurable work budgets, checked arithmetic and explicit incompleteness must preserve the module-specific child semantics.

# Determinism

Pin the existing source and contract revision, child digest set, caller inputs and owner outcome evidence before comparing a future façade. Maintain stable interface names and exact scoped operation identities; no arrival-order tie-break or silent default may change an existing meaning.

# Resource safety

Use only Safe Rust for future implementation. Keep the current module and linked owned child contracts unchanged during this documentary handoff. No active refactor, source move, backend change, external effect or operations are part of this specification. Run a separate dependency/build and resource-safety review before switching any module registration.

# Errors

Report missing child, unresolved existing export, changed signature, ambiguous route, conflicting owner or unavailable qualification separately. Do not treat a missing implementation or incomplete test as success. Keep the existing path selected if any future migration prerequisite remains unresolved.

# Serialization

The documentary façade mapping binds `current_source_path`, `source_sha256`, `planned_facade_path`, exact direct-child path/digest records, and versioned compatibility evidence. The future implementation must maintain existing wire/data representations until an explicitly reviewed versioned transition; no schema change is implied by moving declarations.

# Testing

**Proposed EXT142-FACADE-1904 (NotRun).** Compare the pinned `MAX_PAGE` declaration at source line 40 and all inventoried caller-visible names against the eventual nested façade in an isolated implementation candidate. Check the module-specific behavior described above and the exact child acceptance cases independently; preserve current public paths and qualified outputs, detect missing or duplicated exports, and assert only one Rust module registration is active. Existing local test names observed: `a_cursor_round_trips_and_nothing_else_does`, `a_cursor_from_before_the_seek_still_pages_by_count`, `an_answer_past_the_cursor_is_told_from_the_top_of_the_list`, `a_query_parameter_is_read_from_a_raw_string` No source migration, build, or runtime acceptance was performed.

---

## Reconciled contract: Route-scoped sync cursor dispatch

> Merged unchanged from the former design overlay. It names no source revision, so check its statements about existing behaviour against the current code first. Its requirements add to those above. If the two disagree, a binding ADR decides; without one, record the conflict before implementing.



## Route-scoped sync cursor dispatch

### 14.1 Document identity

**Work package** Route-scoped sync cursor dispatch · P6, P8 and P9

**Status and readiness** D2 candidate, proposed local design for review. Target D4.

**Source path** `rust/apps/api-server/src/pagination.rs` · **Design path** `rust/apps/api-server/src/pagination.rs.md`

**Source revision** `0801fdb6807c99f985a6a8ace878cf9de42345c6` · **Git object** `0a8189a6fa0204d093367e40e536711348ae3dad` · **Review** Generic cursor codec and middleware entry inspected with guarded router and Book sync call site.

**Authority and responsible component** API pagination owns generic v1 paging. The sync handler and authoritative store own scoped v2 cursors.

The accepted repository ADRs govern this supplement. Proposed interfaces and test names below describe future work.

### 14.2 Purpose and scope

Allow existing v1 paging to coexist with v2 sync snapshot cursors without either parser interpreting the other format.

### 14.3 Existing implementation

window sees GET/HEAD limit and cursor before dispatch and decodes the cursor as v1 offset plus optional row ID. It can add x-vimbai-after before the records handler. The protected router composition includes pagination outside the tenancy-guarded records router.

### 14.4 Architectural design

Classify the registered method and canonical route after mount rewrite. Only an exact sync pull with the v2 protocol selector uses native paging. Route admission still precedes any protected lookup.

### 14.5 Directory and file structure

Keep generic window in pagination.rs. Route identity and middleware placement belong to API routing; sync wire and lease formats belong to their existing contracts.

### 14.6 File-level specifications

Use verified route classification to choose GenericPaging or NativeSyncV2. The v2 branch leaves the validated query intact and never carries a caller-supplied internal seek header into the handler.

### 14.7 Behavioural contracts

Treat invalid or duplicate version selectors as transport errors. Pass only exact authorized route scope into native syncing. Do not rewrite or buffer the v2 response via generic paging. Existing v1 routes keep their semantics.

### 14.8 Data contracts

A generic v1 offset carries no Book or device authority. The v2 handle is opaque within the transport stack; only the qualified state reader resolves it.

### 14.9 Financial invariants

Display pagination does not establish financial read rights or permission to post. A v2 page end is distinct from a client locally applied watermark.

### 14.10 Error handling

Emit existing errors for generic v1 and the sync contract errors for v2. Reject protected scope confusion and invalid lease state with redacted diagnostics.

### 14.11 Integration

Coordinate API records and router composition, Go gateway path rewrites, local runtime and dedicated sync server. Include mounted route tests.

### 14.12 Migration

Keep legacy pages until supported clients switch. Enable the v2 bypass only when marker, authority and sequencing have been qualified on all required profiles.

### 14.13 Security and privacy

Do not accept transport metadata as authority. Sanitize internal hop headers and authorize current scope before reading a lease.

### 14.14 Resource management

Apply bounded query and token lengths, checked limits and no generic buffering on native pages.

### 14.15 Implementation sequence

Verify route identity → add native dispatch → exercise middleware behavior on both formats → stage activation.

### 14.16 Verification

Plan opaque_sync_cursor_never_uses_v1_decoder, reserved_seek_header_does_not_cross_native_route, confirmed_path_scope_precedes_cursor_read, and ordinary_pagination_keeps_legacy_shape.

### 14.17 Acceptance criteria

D4 requires scoped route metadata and actual runtime classification tests. Release requires intact native v2 response fields and unchanged supported generic route behavior.

### 14.18 Outstanding decisions

No product change or transport qualification in this batch.
