

# Book synchronization HTTP adaptation

## 14.1 Document identity

**Work package** Book synchronization HTTP adaptation · P2, P6, P8 and P9

**Status and readiness** D2 candidate, proposed local design for review. Target D4.

**Source path** `rust/apps/api-server/src/records.rs` · **Design path** `docs/design/components/rust/apps/api-server/src/records.rs.md`

**Source revision** `0801fdb6807c99f985a6a8ace878cf9de42345c6` · **Git object** `9a4157eaf1488c58343ebae77b0c220d67e4bae2` · **Review** Book membership, device, entry and nearby route registration and scope helpers checked. Whole file was not inspected.

**Authority and responsible component** API records owns transport scope and projection. Domain and store own sync semantics.

The accepted repository ADRs govern this supplement. Proposed interfaces and test names below describe future work.

## 14.2 Purpose and scope

Map approved v2 entry requests, Book membership and device routes to verified engine commands.

## 14.3 Existing implementation

Book handlers extract Book from path and scope_of from headers. Push merges body and query, and pull parses query through merged_request. Device and membership routes coexist on the same record router.

## 14.4 Architectural design

Resolve one authoritative path Book, compare any selector, and pass private actor context and parsed typed request. Put protected admission ahead of replay and domain dispatch.

## 14.5 Directory and file structure

Document only the Book route family in this supplement. Scope middleware, generic idempotency, wire decoders and sync commands each retain ownership.

## 14.6 File-level specifications

Use decode_push_v2 and decode_pull_v2 adapters returning a validated DTO; route to sync application port and project the typed receipt or page.

## 14.7 Behavioural contracts

Reject duplicated selectors, unknown v2 or invalid body before scope-sensitive state changes. Respond to v2 protocol marker and errors consistently. Legacy paths remain separate parser behavior.

## 14.8 Data contracts

In v2 preserve exact sequence text and endpoint-defined fields. Scope data comes from verified context and request path, never merged JSON or query identity.

## 14.9 Financial invariants

API response describes confirmed receipt. It cannot substitute for financial domain authorization or locally applied cursor.

## 14.10 Error handling

Use stable transport codes and no sensitive provider details. No legacy successful body may masquerade as v2.

## 14.11 Integration

Qualify hosted Go mount rewrite, direct engine, local runtime and dedicated sync runtime. Existing tests exercise normal records serving.

## 14.12 Migration

Measure legacy consumers, stage version negotiation and classify unsupported clients. Drain existing legacy operations before enforcing retired semantics.

## 14.13 Security and privacy

Do not rely on raw identity headers for final authorization. Reject scope inconsistencies and bind all responses to current actor/Book.

## 14.14 Resource management

Use profile admission budgets and one bounded body parse with checked frame sizes and exact sequences.

## 14.15 Implementation sequence

Land normalized scope and decoder, then typed storage and receipt path, then compatibility and runtime tests.

## 14.16 Verification

Plan v2_push_does_not_merge_query, book_path_header_must_agree, revoked_actor_cannot_replay_receipt, and protocol_marker_survives_each_runtime.

## 14.17 Acceptance criteria

D4 for this route family requires actual gateway forwarding and version registration, storage port signature and tested wire/authority integration.

## 14.18 Outstanding decisions

Whole-file records spec remains pending. Current adapter and tenant migration are proposals. No runtime tests.
