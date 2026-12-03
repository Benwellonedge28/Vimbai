

# HTTP replay versus transactional sync receipts

## 14.1 Document identity

**Work package** HTTP replay versus transactional sync receipts · P2, P6, P8 and P9

**Status and readiness** D2 candidate, proposed local design for review. Target D4.

**Source path** `rust/apps/api-server/src/idempotency.rs` · **Design path** `docs/design/components/rust/apps/api-server/src/idempotency.rs.md`

**Source revision** `0801fdb6807c99f985a6a8ace878cf9de42345c6` · **Git object** `5fe0029da13ad7628b3f01b3036044d71fef1b59` · **Review** Current claim, fingerprint, replay and update flow and lib.rs composition reviewed.

**Authority and responsible component** API middleware owns legacy HTTP matching. Semantic sync storage owns durable write receipts.

The accepted repository ADRs govern this supplement. Proposed interfaces and test names below describe future work.

## 14.2 Purpose and scope

Preserve the legacy HTTP middleware contract while making v2 replay authoritative only through scoped durable command receipts.

## 14.3 Existing implementation

The generic middleware records separate claim and outcome rows keyed by headers and request fingerprint. It wraps the tenancy-guarded records router in lib.rs. Earlier claims may therefore be considered outside that guarded router. The separate writes do not prove atomic sync effects.

## 14.4 Architectural design

Select the semantic replay path only for recognized versioned sync commands. Move required admission ahead of any protected cached result. Durable receipt lookup and projection reauthorize all replay.

## 14.5 Directory and file structure

idempotency.rs owns compatibility wrapping. API composition owns placement; sync storage owns the atomic receipt and fingerprint.

## 14.6 File-level specifications

Route-class-aware dispatch chooses legacy HTTP replay or the authenticated sync handler. The latter passes the structured command fingerprint and scoped batch identity to the semantic port.

## 14.7 Behavioural contracts

Authorize first. Do not run both claim systems for the same v2 command. Return exact v2 receipt on authorized identical replay. An unresolved state cannot be synthesized from a stale in-progress HTTP claim.

## 14.8 Data contracts

Keep legacy claim keys and status compatibility. V2 receipts use storage-scoped actor, device, Book and batch key plus immutable digest.

## 14.9 Financial invariants

Legacy response caching cannot establish posting, durable synchronization or correctness after restart.

## 14.10 Error handling

Redact internal claim errors. Expired authority or scope mismatch discloses no receipt. Map uncertain commit to typed recoverable failure.

## 14.11 Integration

Align route metadata, tenant middleware order and operation identity parsing. Validate local, hosted and sync middleware composition with protected effects and reads.

## 14.12 Migration

Inventory legacy clients and claims. Change only recognized v2 routing first. Reconcile historical uncertain outcomes before a client switches formats for new operations.

## 14.13 Security and privacy

Require current session, membership and action evidence on replay. Keep cached response bodies protected and bounded and no credential logs.

## 14.14 Resource management

Enforce stream/decode limits before storage access. Bound legacy cached bodies and apply configured receipt retention only with replay horizon evidence.

## 14.15 Implementation sequence

Specify route marker and auth extraction → implement semantic receipt integration → validate protected read ordering → run compatibility and replay tests.

## 14.16 Verification

Plan v2_skips_legacy_claim_writes, admission_precedes_cached_result, and timeout_replays_only_the_same_semantic_command.

## 14.17 Acceptance criteria

D4 remains pending confirmed router composition and receipt transaction port. Release requires no unauthorized cache disclosure and no double handling of the same request.

## 14.18 Outstanding decisions

No changes to current middleware behavior have been made.
