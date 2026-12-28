# File companion: currencies_page.dart

## As built, 2026-12-27

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

| Rule | Where it is tested |
| --- | --- |
| Currencies in use are offered first. Ended ones come last, because old documents may still need them | `test/features/banking/currencies_test.dart` |
| "Added" is said only when the Book, read again, holds the currency. Otherwise the page says it is not confirmed, and sends nothing twice | same file |
| A button opens the page that changes the Book's money | No test yet |
| A money of one's own can be added | `apps/flutter/test/features/banking/currencies_test.dart` |

The list to choose from is in `currency_chooser.dart`, which the page for a new Book uses too.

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
