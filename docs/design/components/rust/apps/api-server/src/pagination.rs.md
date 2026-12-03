

# Route-scoped sync cursor dispatch

## 14.1 Document identity

**Work package** Route-scoped sync cursor dispatch · P6, P8 and P9

**Status and readiness** D2 candidate, proposed local design for review. Target D4.

**Source path** `rust/apps/api-server/src/pagination.rs` · **Design path** `docs/design/components/rust/apps/api-server/src/pagination.rs.md`

**Source revision** `0801fdb6807c99f985a6a8ace878cf9de42345c6` · **Git object** `0a8189a6fa0204d093367e40e536711348ae3dad` · **Review** Generic cursor codec and middleware entry inspected with guarded router and Book sync call site.

**Authority and responsible component** API pagination owns generic v1 paging. The sync handler and authoritative store own scoped v2 cursors.

The accepted repository ADRs govern this supplement. Proposed interfaces and test names below describe future work.

## 14.2 Purpose and scope

Allow existing v1 paging to coexist with v2 sync snapshot cursors without either parser interpreting the other format.

## 14.3 Existing implementation

window sees GET/HEAD limit and cursor before dispatch and decodes the cursor as v1 offset plus optional row ID. It can add x-vimbai-after before the records handler. The protected router composition includes pagination outside the tenancy-guarded records router.

## 14.4 Architectural design

Classify the registered method and canonical route after mount rewrite. Only an exact sync pull with the v2 protocol selector uses native paging. Route admission still precedes any protected lookup.

## 14.5 Directory and file structure

Keep generic window in pagination.rs. Route identity and middleware placement belong to API routing; sync wire and lease formats belong to their existing contracts.

## 14.6 File-level specifications

Use verified route classification to choose GenericPaging or NativeSyncV2. The v2 branch leaves the validated query intact and never carries a caller-supplied internal seek header into the handler.

## 14.7 Behavioural contracts

Treat invalid or duplicate version selectors as transport errors. Pass only exact authorized route scope into native syncing. Do not rewrite or buffer the v2 response via generic paging. Existing v1 routes keep their semantics.

## 14.8 Data contracts

A generic v1 offset carries no Book or device authority. The v2 handle is opaque within the transport stack; only the qualified state reader resolves it.

## 14.9 Financial invariants

Display pagination does not establish financial read rights or permission to post. A v2 page end is distinct from a client locally applied watermark.

## 14.10 Error handling

Emit existing errors for generic v1 and the sync contract errors for v2. Reject protected scope confusion and invalid lease state with redacted diagnostics.

## 14.11 Integration

Coordinate API records and router composition, Go gateway path rewrites, local runtime and dedicated sync server. Include mounted route tests.

## 14.12 Migration

Keep legacy pages until supported clients switch. Enable the v2 bypass only when marker, authority and sequencing have been qualified on all required profiles.

## 14.13 Security and privacy

Do not accept transport metadata as authority. Sanitize internal hop headers and authorize current scope before reading a lease.

## 14.14 Resource management

Apply bounded query and token lengths, checked limits and no generic buffering on native pages.

## 14.15 Implementation sequence

Verify route identity → add native dispatch → exercise middleware behavior on both formats → stage activation.

## 14.16 Verification

Plan opaque_sync_cursor_never_uses_v1_decoder, reserved_seek_header_does_not_cross_native_route, confirmed_path_scope_precedes_cursor_read, and ordinary_pagination_keeps_legacy_shape.

## 14.17 Acceptance criteria

D4 requires scoped route metadata and actual runtime classification tests. Release requires intact native v2 response fields and unchanged supported generic route behavior.

## 14.18 Outstanding decisions

No product change or transport qualification in this batch.
