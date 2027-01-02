# File companion: books_page.dart

## As built, 2027-01-01

Every word on this page, in its dialogs and in the notes it shows after a move, an invitation or a sync, is said in the app's language
through `context.say` and `context.sayWith`, with French, Portuguese and Spanish held for each.

**Exact source:** [apps/flutter/lib/features/books/presentation/books_page.dart](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/apps/flutter/lib/features/books/presentation/books_page.dart)

**Git blob:** `dcb4e0d650e40a9438e7bcd74473d9581071b7d2` · 22121 bytes · mode `100644`

**Profile and scope:** Flutter presentation. Scope applies to this pinned file only. [Implementation profiles](../../../../../../review/BATCH-106-PATH-READINESS-PROFILES.md).

The file identity and existing path are verified from the pinned Git tree; the assigned profile is a proposed boundary inferred from the path, not a source-level audit.

**Acceptance (NotRun):** Select the qualified and failed/unavailable case in the assigned profile. Before marking this file ready, record the precise callable/command, required input, unchanged legacy output, and independently observed effect or no-effect.

Preserve legacy behavior and existing public interfaces until explicitly replaced under a versioned compatibility plan. Report source drift, missing ownership or unclear file semantics as blocked readiness, not as an assumed success.

[Adjacent design](../../../../FLUTTER-DESIGN.md).


## Batch 107 readiness rider: Preserve source and scope of Book selection

[Review scope](../../../../../../review/BATCH-107-MOBILE-IMPLEMENTATION-PACKET.md). Existing design and scoped repository observations reconciled in this mobile implementation packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `dcb4e0d650e40a9438e7bcd74473d9581071b7d2`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Books presentation; server decides access

**Typed input and preconditions:** Book list revision, local provenance, organization source and saved active ID; pinned mixes these inputs.

**Required result:** Authorized cached Book can reopen within selected profile labeled stale or local

**Failure/no-effect boundary:** Preferences cannot make pending/revoked Book active

**Acceptance cases (NotRun):**

- B107-11-A: Reachability fails after qualified B1 load and stale display survives
- B107-11-B: Revoked B1 remains refused despite saved selection


## Distinguish reading the notice from accepting the Book

### Ownership

This file owns invitation row display and refresh, including accepted membership with data not yet ready.

### Does not own

This file does not own acceptance itself, notification read timestamps, alert closure or membership issuance.

### Invariants

Passive inbox read cannot invoke acceptance; owner membership and device availability are separate facts.

### Integration

~~~text
owner inbox and membership snapshots
   ↓
Books page invitation row
   ↓
status and explicit Accept action
~~~

### Scalability

Page snapshots and coalesce refreshes per Book without merging unrelated rows.

### Determinism

Use a fixed owner membership revision with separately scoped local readiness.

### Resource safety

Allow one in-flight explicit Accept per row; refresh never submits an acceptance.

### Errors

Pending, accepted but locally unavailable, and unknown remain distinct.

### Serialization

Keep notification-read state separate from owner membership and alert closure fields.

### Testing

Proposed; NotRun. Mark a notice read while owner membership is Pending. Accept call count stays zero and the row continues to show pending without an alert closure.

Provenance: pinned owner source, line 455; original design case `rust/crates/platform/books/PROFILE-ACCEPTANCE.md#IN75-10`.
