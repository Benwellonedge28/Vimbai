# File companion: invoices_page.dart

## As built, 2026-12-27

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

Raising an invoice and the list of them.

| Rule | Where it is tested |
| --- | --- |
| A due date on a day of rest or a holiday is said, and the next working day is offered. Nothing is moved by itself | "a due date on a day of rest offers the next working day" in `apps/flutter/test/features/invoicing/raise_with_discount_test.dart` |

**Exact source:** [apps/flutter/lib/features/invoicing/presentation/invoices_page.dart](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/apps/flutter/lib/features/invoicing/presentation/invoices_page.dart)

**Git blob:** `cc3147da08785a0763a8e54b3f155dbf77b3cdcd` · 24264 bytes · mode `100644`

**Profile and scope:** Flutter presentation. Scope applies to this pinned file only. [Implementation profiles](../../../../../../review/BATCH-106-PATH-READINESS-PROFILES.md).

The file identity and existing path are verified from the pinned Git tree; the assigned profile is a proposed boundary inferred from the path, not a source-level audit.

**Acceptance (NotRun):** Select the qualified and failed/unavailable case in the assigned profile. Before marking this file ready, record the precise callable/command, required input, unchanged legacy output, and independently observed effect or no-effect.

Preserve legacy behavior and existing public interfaces until explicitly replaced under a versioned compatibility plan. Report source drift, missing ownership or unclear file semantics as blocked readiness, not as an assumed success.

[Adjacent design](../../../../FLUTTER-DESIGN.md).


## Reconciled implementation contract: Invoice register empty and total status

### Ownership

This file owns Render listed invoices and distinguish verified empty from unavailable or incomplete input.

### Does not own

This file does not own Do not issue invoices, post entries, call APIs, or add payment actions.

### Invariants

Current display defaults null _held to empty, then shows No invoices raised yet; owedAcross is a view of held entries only. A qualified read labels no invoices or no outstanding amount only with full same-cut coverage.

### Integration

~~~text
Local synthetic register snapshot and status
   ↓
Invoice register empty and total status
   ↓
Flutter invoice register and accessibility labels
~~~

### Scalability

Scope visible rows and preserve a bounded partial result explicitly.

### Determinism

Pin Book and source cut; exact amounts and zero remain distinct from missing.

### Resource safety

No remote calls or changes to existing interactions; widget tests inject model data.

### Errors

Distinguish loading, could-not-read, missing result, incomplete prefix and verified empty.

### Serialization

Preserve current invoice state records and layout; version any separate evidence or coverage flag.

### Testing

**Proposed; NotRun.** Compare null held result, incomplete empty prefix and complete empty register; only the third may say no invoices. Preserve legacy complete-list total.
