# File companion: where_you_stand_page.dart

## As built, 2026-12-27

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

The profit card says from which day it is counted.

| Rule | Where it is tested |
| --- | --- |
| The profit card says from which day it is counted | `apps/flutter/test/features/overview/where_you_stand_test.dart` |

**Exact source:** [apps/flutter/lib/features/overview/presentation/where_you_stand_page.dart](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/apps/flutter/lib/features/overview/presentation/where_you_stand_page.dart)

**Git blob:** `8c30a0becabaeb727360bda15d4f41c8356d6fa1` · 8542 bytes · mode `100644`

**Profile and scope:** Flutter presentation. Scope applies to this pinned file only. [Implementation profiles](../../../../../../review/BATCH-106-PATH-READINESS-PROFILES.md).

The file identity and existing path are verified from the pinned Git tree; the assigned profile is a proposed boundary inferred from the path, not a source-level audit.

**Acceptance (NotRun):** Select the qualified and failed/unavailable case in the assigned profile. Before marking this file ready, record the precise callable/command, required input, unchanged legacy output, and independently observed effect or no-effect.

Preserve legacy behavior and existing public interfaces until explicitly replaced under a versioned compatibility plan. Report source drift, missing ownership or unclear file semantics as blocked readiness, not as an assumed success.

[Adjacent design](../../../../FLUTTER-DESIGN.md).


## Reconciled implementation contract: Overview cards keep result availability independent

### Ownership

This file owns Own the local Flutter overview cards keep result availability independent boundary without changing source calculations or established widget behavior for verified inputs.

### Does not own

This file does not own No platform authentication, remote requests, payment or ledger effects, access decisions, or financial interpretation.

### Invariants

The screen uses per-reading state; a card read not available cannot be represented as the same thing as a verified zero from another card or reused to claim the combined overview is complete.

### Integration

~~~text
Synthetic separate reading outcomes at a fixed local cut
   ↓
Overview cards keep result availability independent
   ↓
Local Where-you-stand overview cards
~~~

### Scalability

Bound and render each supplied card independently without collapsing incomplete pages.

### Determinism

Preserve the exact source edition for each reading; a refresh does not import the old cut into a new caption.

### Resource safety

Use bounded local fixture data, cooperative view cancellation where applicable, and no credentials, sensitive data or remote resources.

### Errors

Give the named read/decode/coverage state a typed unavailable or incompatible result; verified empty/zero remains distinct and a refusal changes no owner state.

### Serialization

Keep card labels and exact display values stable; store qualification as an independent local view state.

### Testing

**Proposed; NotRun.** Supply one complete zero card, one missing card and one delayed older reading after the cut changed. Show distinct statuses without overwriting newer scope.
