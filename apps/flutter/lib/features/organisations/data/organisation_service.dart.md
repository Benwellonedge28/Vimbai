# File companion: organisation_service.dart

**Exact source:** [apps/flutter/lib/features/organisations/data/organisation_service.dart](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/apps/flutter/lib/features/organisations/data/organisation_service.dart)

**Git blob:** `7e60191d59a6049e86ac87f78d6a50b87bd0be7b` · 7533 bytes · mode `100644`

**Profile and scope:** Flutter data/service. Scope applies to this pinned file only. [Implementation profiles](../../../../../../review/BATCH-106-PATH-READINESS-PROFILES.md).

The file identity and existing path are verified from the pinned Git tree; the assigned profile is a proposed boundary inferred from the path, not a source-level audit.

**Acceptance (NotRun):** Select the qualified and failed/unavailable case in the assigned profile. Before marking this file ready, record the precise callable/command, required input, unchanged legacy output, and independently observed effect or no-effect.

Preserve legacy behavior and existing public interfaces until explicitly replaced under a versioned compatibility plan. Report source drift, missing ownership or unclear file semantics as blocked readiness, not as an assumed success.

[Adjacent design](../../../../FLUTTER-DESIGN.md).


## Implementation upgrade

Keep Book move intent and confirmed membership state independent; reconcile a missing reply by checking most recent exact organization Book outcome instead of repeating the move.

## Proposed acceptance (NotRun)

Fake moveBook accepts Book A into Org O then drops first response. Query O with exact Book ID, observe the qualifying state, and verify only one move call was made.

---

## Reconciled contract: One-way Book attachment client

> Merged unchanged from the former design overlay. It names no source revision, so check its statements about existing behaviour against the current code first. Its requirements add to those above. If the two disagree, a binding ADR decides; without one, record the conflict before implementing.



## One-way Book attachment client

### 14.1 Document identity

**Work package** One-way Book attachment client · P2, P6, P8 and P9

**Status and readiness** D2 candidate, proposed local design for review. Target D4.

**Source path** `apps/flutter/lib/features/organisations/data/organisation_service.dart` · **Design path** `apps/flutter/lib/features/organisations/data/organisation_service.dart.md`

**Source revision** `0801fdb6807c99f985a6a8ace878cf9de42345c6` · **Git object** `7e60191d59a6049e86ac87f78d6a50b87bd0be7b` · **Review** Complete service, makePrivate call sites in sheet, and related service and widget tests located.

**Authority and responsible component** Flutter organisations data layer owns transport and user projection. ADR-010 and the owner define one-way attachment.

The accepted repository ADRs govern this supplement. Proposed interfaces and test names below describe future work.

### 14.2 Purpose and scope

Retain organisation routes and movement into an organisation while withdrawing the retired detach operation.

### 14.3 Existing implementation

moveBook sends PUT and makePrivate sends DELETE for the same qualified route. The organisation sheet calls makePrivate. Service tests exercise successful and refused DELETE.

### 14.4 Architectural design

Remove the client detachment affordance and dependency in the coordinated cutover. Preserve attachment only after explicit current capability confirmation.

### 14.5 Directory and file structure

organisation_service.dart owns client transport, put_book_in_organisation_sheet.dart owns presentation and API identity owns handler registration.

### 14.6 File-level specifications

Retain moveBook, books and ofBook contracts until qualified successors. Plan deletion of makePrivate after sheet and other callers migrate. Preserve established failure projection.

### 14.7 Behavioural contracts

Keep existing attached Books attached. Resolve unknown organisation visibility as a distinct state. Never offer to move a Book if attachment is unknown or it already has an owning organisation. Server remains authoritative.

### 14.8 Data contracts

Use verified organisation/Book IDs, action capability and current ownership evidence. Null from ofBook currently means no visible managed organisation, not globally standalone.

### 14.9 Financial invariants

The operation changes scope authority only. Historical transactions and audit state remain unchanged.

### 14.10 Error handling

Handle permission, failure, stale capability and network errors without silently making a Book private. Version or removed-route responses have no local ownership effects.

### 14.11 Integration

Coordinate service, sheet, API identity and generated routes. Preserve approved attach behavior, negative cases and direct server enforcement.

### 14.12 Migration

Ship a client without the old affordance ahead of withdrawing the route when possible. Identify supported old clients and compatibility window. Retain telemetry/verification only within approved evidence boundaries.

### 14.13 Security and privacy

Require verified action capability and qualified target. Do not let presentation state confer authority. Redact internal error details.

### 14.14 Resource management

Prefer scoped server ownership projection over sequential list probing when approved. Preserve cancellable network and device profiles.

### 14.15 Implementation sequence

Find released callers → update user-facing capability projection and sheet → revise service tests → retire API route on the approved schedule.

### 14.16 Verification

Plan no_private_action_for_attached_book, unknown_owner_cannot_offer_attach, and attachment_eligibility_remains_server_enforced.

### 14.17 Acceptance criteria

D4 requires validated Flutter capability source and approved compatibility cutover. No detachment effect after the release.

### 14.18 Outstanding decisions

Course approved by owner. Actual deployed-client migration and test evidence remain open.
