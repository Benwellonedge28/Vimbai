# File companion: could_not_read.dart

## As built, 2027-01-01

Every word on this note, is said in the app's language through `context.say` and `context.sayWith`, with French,
Portuguese and Spanish held for each.

**Exact source:** [apps/flutter/lib/core/widgets/could_not_read.dart](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/apps/flutter/lib/core/widgets/could_not_read.dart)

**Git blob:** `07c978afb549cdce600c6f9f5dd1829ceed67cc6` · 1929 bytes · mode `100644`

**Profile and scope:** Flutter presentation. Scope applies to this pinned file only. [Implementation profiles](../../../../../review/BATCH-106-PATH-READINESS-PROFILES.md).

The file identity and existing path are verified from the pinned Git tree; the assigned profile is a proposed boundary inferred from the path, not a source-level audit.

**Acceptance (NotRun):** Select the qualified and failed/unavailable case in the assigned profile. Before marking this file ready, record the precise callable/command, required input, unchanged legacy output, and independently observed effect or no-effect.

Preserve legacy behavior and existing public interfaces until explicitly replaced under a versioned compatibility plan. Report source drift, missing ownership or unclear file semantics as blocked readiness, not as an assumed success.

[Adjacent design](../../../FLUTTER-DESIGN.md).


## Batch 107 readiness rider: Keep failure separate from empty results

[Review scope](../../../../../review/BATCH-107-MOBILE-IMPLEMENTATION-PACKET.md). Existing design and scoped repository observations reconciled in this mobile implementation packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `07c978afb549cdce600c6f9f5dd1829ceed67cc6`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Presentation

**Typed input and preconditions:** ScopedFailure, safe message and optional read retry; pinned reason removes exception prefix.

**Required result:** Render sanitized failure and approved retry distinctly from confirmed empty or stale view

**Failure/no-effect boundary:** Do not display raw protected diagnostics or retry a mutation through a read widget

**Acceptance cases (NotRun):**

- B107-10-A: Confirmed empty is not CouldNotRead
- B107-10-B: Offline failure shows helpful retry without measured zero


## Reconciled implementation contract: Read error versus empty state

### Ownership

This file owns Own the local Flutter read error versus empty state boundary without changing source calculations or established widget behavior for verified inputs.

### Does not own

This file does not own No platform authentication, remote requests, payment or ledger effects, access decisions, or financial interpretation.

### Invariants

CouldNotRead currently calls toString and strips one Exception prefix; the button appears only when a callback is present. Keep failed read separate from empty and show reviewed local error reason classes instead of raw diagnostic text in qualified views.

### Integration

~~~text
Synthetic typed display error and optional inert callback
   ↓
Read error versus empty state
   ↓
Reusable Flutter read-error widget
~~~

### Scalability

Render bounded reason text and avoid materializing logs.

### Determinism

Use stable user-facing wording for the same reason class; callback availability does not certify success.

### Resource safety

Use bounded local fixture data, cooperative view cancellation where applicable, and no credentials, sensitive data or remote resources.

### Errors

Give the named read/decode/coverage state a typed unavailable or incompatible result; verified empty/zero remains distinct and a refusal changes no owner state.

### Serialization

Preserve the widget constructor surface; reviewed reason codes may be added separately from internal diagnostics.

### Testing

**Proposed; NotRun.** Inject null error, a local reviewed reason and an unreviewed dummy exception; user sees safe fallback, not an empty ledger or raw unrelated diagnostics. Verify optional button presence without invoking an API.
