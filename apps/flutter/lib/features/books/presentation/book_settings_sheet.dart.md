# File companion: book_settings_sheet.dart

## As built, 2027-01-01

Every word on this sheet, in its dialogs and in the notes it shows after a change, is said in the app's language through `context.say`
and `context.sayWith`, with French, Portuguese and Spanish held for each.

**Exact source:** [apps/flutter/lib/features/books/presentation/book_settings_sheet.dart](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/apps/flutter/lib/features/books/presentation/book_settings_sheet.dart)

**Git blob:** `aa47485c4d7d137575564d4b962aaa9051947d64` · 23057 bytes · mode `100644`

**Profile and scope:** Flutter presentation. Scope applies to this pinned file only. [Implementation profiles](../../../../../../review/BATCH-106-PATH-READINESS-PROFILES.md).

The file identity and existing path are verified from the pinned Git tree; the assigned profile is a proposed boundary inferred from the path, not a source-level audit.

**Acceptance (NotRun):** Select the qualified and failed/unavailable case in the assigned profile. Before marking this file ready, record the precise callable/command, required input, unchanged legacy output, and independently observed effect or no-effect.

Preserve legacy behavior and existing public interfaces until explicitly replaced under a versioned compatibility plan. Report source drift, missing ownership or unclear file semantics as blocked readiness, not as an assumed success.

[Adjacent design](../../../../FLUTTER-DESIGN.md).


## Batch 107 readiness rider: Do not infer membership authority from missing rows

[Review scope](../../../../../../review/BATCH-107-MOBILE-IMPLEMENTATION-PACKET.md). Existing design and scoped repository observations reconciled in this mobile implementation packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `aa47485c4d7d137575564d4b962aaa9051947d64`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Tenancy grant, Books edit, UI

**Typed input and preconditions:** Exact Book ID, expected edit revision and fresh grant; member load and ownership read are separate in pinned UI.

**Required result:** Apply only respective authorized edit and label result by its own evidence

**Failure/no-effect boundary:** Offline member panel or stale role cannot mutate membership/ownership

**Acceptance cases (NotRun):**

- B107-14-A: Fresh authorized rename updates same Book
- B107-14-B: Unknown member load leaves permissions unknown with no mutation


## Keep invitation preview outside live dispatch

### Ownership

This file owns invitation composition and confirmation state in Book settings.

### Does not own

This file does not own recipient lookup, inbox delivery or membership issuance.

### Invariants

Opening, copying or dismissing the preview produces only an inert local draft. Only explicit confirmation invokes the existing invite service.

### Integration

~~~text
Book settings form
   ↓
invitation preview or confirmation
   ↓
local draft or authorized invite service
~~~

### Scalability

Scope one explicit submission to the selected Book without capping invitation history.

### Determinism

Preview output follows its draft fields; a confirmed submission keeps the original operation identity through outcome lookup.

### Resource safety

Release local form resources on dismiss or unmount; do not attempt transport from the preview.

### Errors

Draft, Submitted, Unknown and rejected states remain distinct from confirmed inbox receipt.

### Serialization

Keep preview draft state local; only live commands get a submission reference.

### Testing

Proposed; NotRun. Open, copy and dismiss a mocked preview. Invite and notification call counts are zero; inbox and membership state are unchanged.

Provenance: pinned owner source, line 427; original design case `rust/crates/platform/books/PROFILE-ACCEPTANCE.md#IN75-16`.
