# File companion: find_page.dart

**Exact source:** [apps/flutter/lib/features/find/presentation/find_page.dart](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/apps/flutter/lib/features/find/presentation/find_page.dart)

**Git blob:** `7c1c39807db366fe62182573011993c93618fdd9` · 6482 bytes · mode `100644`

**Profile and scope:** Flutter presentation. Scope applies to this pinned file only. [Implementation profiles](../../../../../../review/BATCH-106-PATH-READINESS-PROFILES.md).

The file identity and existing path are verified from the pinned Git tree; the assigned profile is a proposed boundary inferred from the path, not a source-level audit.

**Acceptance (NotRun):** Select the qualified and failed/unavailable case in the assigned profile. Before marking this file ready, record the precise callable/command, required input, unchanged legacy output, and independently observed effect or no-effect.

Preserve legacy behavior and existing public interfaces until explicitly replaced under a versioned compatibility plan. Report source drift, missing ownership or unclear file semantics as blocked readiness, not as an assumed success.

[Adjacent design](../../../../FLUTTER-DESIGN.md).


## Implementation upgrade

The page guards successful searches with _asked but its failure branch checks only mounted. A stale failed query must not clear the spinner or show an error for a newer search; opening an entry still needs a qualified current-Book detail read.

## Proposed acceptance (NotRun)

Start query rent, then wages. Reject rent after wages starts and verify no obsolete error or false loading completion; return wages hits and open one via a fresh exact-ID detail read. If that current read is unavailable, display failure rather than synthesize details from a hit.
