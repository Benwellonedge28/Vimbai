# File companion: book_activity_sheet.dart

**Exact source:** [apps/flutter/lib/features/books/presentation/book_activity_sheet.dart](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/apps/flutter/lib/features/books/presentation/book_activity_sheet.dart)

**Git blob:** `4601eb67f90f5e92bf667bbef958e431dbb7bd4c` · 6577 bytes · mode `100644`

**Profile and scope:** Flutter presentation. Scope applies to this pinned file only. [Implementation profiles](../../../../../../review/BATCH-106-PATH-READINESS-PROFILES.md).

The file identity and existing path are verified from the pinned Git tree; the assigned profile is a proposed boundary inferred from the path, not a source-level audit.

**Acceptance (NotRun):** Select the qualified and failed/unavailable case in the assigned profile. Before marking this file ready, record the precise callable/command, required input, unchanged legacy output, and independently observed effect or no-effect.

Preserve legacy behavior and existing public interfaces until explicitly replaced under a versioned compatibility plan. Report source drift, missing ownership or unclear file semantics as blocked readiness, not as an assumed success.

[Adjacent design](../../../../FLUTTER-DESIGN.md).


## Batch 107 readiness rider: Keep audit events distinct from person labels

[Review scope](../../../../../../review/BATCH-107-MOBILE-IMPLEMENTATION-PACKET.md). Existing design and scoped repository observations reconciled in this mobile implementation packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `4601eb67f90f5e92bf667bbef958e431dbb7bd4c`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Activity service and presentation

**Typed input and preconditions:** BookScope, audit cut and optional display label map; pinned reads activity and members separately.

**Required result:** Preserve actor ID/redacted label on independently authorized event even where label unavailable

**Failure/no-effect boundary:** Missing labels or permission are not empty history or authority

**Acceptance cases (NotRun):**

- B107-15-A: Authorized event and absent label retains opaque actor ref
- B107-15-B: Revoked access restricts cached activity without asserting that none ever existed


## Reconciled implementation contract: Book activity snapshots preserve absent actor and missing coverage

### Ownership

This file owns Own the local Flutter book activity snapshots preserve absent actor and missing coverage boundary without changing source calculations or established widget behavior for verified inputs.

### Does not own

This file does not own No platform authentication, remote requests, payment or ledger effects, access decisions, or financial interpretation.

### Invariants

The existing view shows an empty-state only after loading finishes without error and uses Somebody for an empty actor label. A display fallback is neither identity verification nor evidence that every activity page was read.

### Integration

~~~text
Synthetic local activity rows with opaque subject references and pinned scope
   ↓
Book activity snapshots preserve absent actor and missing coverage
   ↓
Read-only activity sheet
~~~

### Scalability

Bound visible history and flag missing pages instead of turning them into no activity.

### Determinism

Keep original Book and activity date cut; a display actor label cannot become a stable ID.

### Resource safety

Use bounded local fixture data, cooperative view cancellation where applicable, and no credentials, sensitive data or remote resources.

### Errors

Give the named read/decode/coverage state a typed unavailable or incompatible result; verified empty/zero remains distinct and a refusal changes no owner state.

### Serialization

Retain current activity status and fallback labels; actor identifier and coverage remain independent.

### Testing

**Proposed; NotRun.** Render filtered empty-prefix and complete-empty fixtures separately, then show one row with absent actor label and an opaque reference without inferring identity.
