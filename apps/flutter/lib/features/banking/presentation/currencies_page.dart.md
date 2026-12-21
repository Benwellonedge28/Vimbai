# File companion: currencies_page.dart

**Exact source:** [apps/flutter/lib/features/banking/presentation/currencies_page.dart](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/apps/flutter/lib/features/banking/presentation/currencies_page.dart)

**Git blob:** `66ca2026c165937f7b8e5513e248c607737a77d0` · 6916 bytes · mode `100644`

**Profile and scope:** Flutter presentation. Scope applies to this pinned file only. [Implementation profiles](../../../../../../review/BATCH-106-PATH-READINESS-PROFILES.md).

The file identity and existing path are verified from the pinned Git tree; the assigned profile is a proposed boundary inferred from the path, not a source-level audit.

**Acceptance (NotRun):** Select the qualified and failed/unavailable case in the assigned profile. Before marking this file ready, record the precise callable/command, required input, unchanged legacy output, and independently observed effect or no-effect.

Preserve legacy behavior and existing public interfaces until explicitly replaced under a versioned compatibility plan. Report source drift, missing ownership or unclear file semantics as blocked readiness, not as an assumed success.

[Adjacent design](../../../../FLUTTER-DESIGN.md).


## Implementation upgrade

The pinned page posts an add request then reloads currencies. In the upgraded page show Added only if same-Book reread actually contains the normalized chosen code; an incomplete or failed reread leaves an unresolved request, not look-alike success or auto-repeat.

## Proposed acceptance (NotRun)

Choose EUR in Book A. Acknowledge POST but reread only USD, then assert EUR is not confirmed, no second POST occurs, and the view remains unresolved. Return a same-Book qualified EUR on a later reread and confirm; return EUR from another Book and still withhold confirmation.
