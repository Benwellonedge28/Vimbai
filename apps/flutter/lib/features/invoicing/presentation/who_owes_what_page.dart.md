# File companion: who_owes_what_page.dart

**Exact source:** [apps/flutter/lib/features/invoicing/presentation/who_owes_what_page.dart](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/apps/flutter/lib/features/invoicing/presentation/who_owes_what_page.dart)

**Git blob:** `8f5eb77ce56e75637e4f6fedca24f821ce27b6a2` · 4332 bytes · mode `100644`

**Profile and scope:** Flutter presentation. Scope applies to this pinned file only. [Implementation profiles](../../../../../../review/BATCH-106-PATH-READINESS-PROFILES.md).

The file identity and existing path are verified from the pinned Git tree; the assigned profile is a proposed boundary inferred from the path, not a source-level audit.

**Acceptance (NotRun):** Select the qualified and failed/unavailable case in the assigned profile. Before marking this file ready, record the precise callable/command, required input, unchanged legacy output, and independently observed effect or no-effect.

Preserve legacy behavior and existing public interfaces until explicitly replaced under a versioned compatibility plan. Report source drift, missing ownership or unclear file semantics as blocked readiness, not as an assumed success.

[Adjacent design](../../../../FLUTTER-DESIGN.md).


## Reconciled implementation contract: Open balances and debtor coverage

### Ownership

This file owns Present listed owing and due-date hints without inferring that all eligible invoices were included.

### Does not own

This file does not own Do not transfer funds, contact debtors, or change invoice balances or source calls.

### Invariants

The view has an owing.isEmpty path; an empty debtor projection is not proof of zero outstanding before full comparable collection. Keep absent earliest due date distinct from not-yet-due.

### Integration

~~~text
Synthetic scoped debtor summary and coverage at a fixed cut
   ↓
Open balances and debtor coverage
   ↓
Flutter debtor list and accessible summary
~~~

### Scalability

Display a bounded page with explicit incomplete indication and preserve already qualified rows.

### Determinism

Use stable customer references and fixed Book/date cut; an unpopulated due date stays missing.

### Resource safety

Reuse exact amounts; do not fetch or expose protected details to make a heading look complete.

### Errors

Use pending/no result for missing scope or report, and explicit empty for verified absence only.

### Serialization

Keep existing invoice count, earliest due and exact amount fields with separate qualification state.

### Testing

**Proposed; NotRun.** Compare an empty incomplete summary with verified empty and one row whose date is unknown; three outcomes remain distinguishable.
