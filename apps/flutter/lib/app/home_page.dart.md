# File companion: home_page.dart

**Exact source:** [apps/flutter/lib/app/home_page.dart](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/apps/flutter/lib/app/home_page.dart)

**Git blob:** `d722e26a2504a0251719b91ff9ead4026a42a855` · 26572 bytes · mode `100644`

**Profile and scope:** Mobile entry/config. Scope applies to this pinned file only. [Implementation profiles](../../../../review/BATCH-106-PATH-READINESS-PROFILES.md).

The file identity and existing path are verified from the pinned Git tree; the assigned profile is a proposed boundary inferred from the path, not a source-level audit.

**Acceptance (NotRun):** Select the qualified and failed/unavailable case in the assigned profile. Before marking this file ready, record the precise callable/command, required input, unchanged legacy output, and independently observed effect or no-effect.

Preserve legacy behavior and existing public interfaces until explicitly replaced under a versioned compatibility plan. Report source drift, missing ownership or unclear file semantics as blocked readiness, not as an assumed success.

[Adjacent design](../../FLUTTER-DESIGN.md).


## Implementation upgrade

An unread Book refresh is distinct from a successfully loaded empty Book list; when present, fallback local Book rows retain identity and unread status.

## Proposed acceptance (NotRun)

Inject a Book reader that returns an empty list, then one that throws, and require distinct empty and unread states. A fallback fixture must retain its exact original Book ID.
