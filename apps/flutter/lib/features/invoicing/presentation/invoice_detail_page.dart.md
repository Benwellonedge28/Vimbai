# File companion: invoice_detail_page.dart

**Exact source:** [apps/flutter/lib/features/invoicing/presentation/invoice_detail_page.dart](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/apps/flutter/lib/features/invoicing/presentation/invoice_detail_page.dart)

**Git blob:** `37a4880c167036d060f51b49774a7af4e41d81a8` · 22996 bytes · mode `100644`

**Profile and scope:** Flutter presentation. Scope applies to this pinned file only. [Implementation profiles](../../../../../../review/BATCH-106-PATH-READINESS-PROFILES.md).

The file identity and existing path are verified from the pinned Git tree; the assigned profile is a proposed boundary inferred from the path, not a source-level audit.

**Acceptance (NotRun):** Select the qualified and failed/unavailable case in the assigned profile. Before marking this file ready, record the precise callable/command, required input, unchanged legacy output, and independently observed effect or no-effect.

Preserve legacy behavior and existing public interfaces until explicitly replaced under a versioned compatibility plan. Report source drift, missing ownership or unclear file semantics as blocked readiness, not as an assumed success.

[Adjacent design](../../../../FLUTTER-DESIGN.md).


## Reconciled implementation contract: Invoice detail settlement label qualified by evidence

### Ownership

This file owns Show the existing invoice status and exact balance without upgrading a paid label to confirmed settlement.

### Does not own

This file does not own Do not collect money, post to a ledger, initiate any workflow or change API calls.

### Invariants

The current title uses status paid alone to display Settled and independently computes outstanding. A qualified detail view may display verified settlement only with independent same-invoice, same-scope application evidence, and must not hide a conflicting remaining amount.

### Integration

~~~text
Synthetic issued invoice and explicitly separate qualified application evidence
   ↓
Invoice detail settlement label qualified by evidence
   ↓
Local Flutter status and receipt view
~~~

### Scalability

Bound the summary and avoid loading unrelated payment histories for a label.

### Determinism

Match exact invoice ID, currency, cut and evidence edition rather than receipt description or local response order.

### Resource safety

Read-only display fixtures; do not tap payment or posting actions to exercise this contract.

### Errors

Distinguish legacy paid label, observed payment, verified application, mismatched amount and outstanding amount.

### Serialization

Keep original invoice number, exact due, paid and outstanding values; evidence grade is a separate field.

### Testing

**Proposed; NotRun.** Render a paid label when 70 is still outstanding and evidence is absent; do not display confirmed settlement. Then show verified zero only with matching qualified evidence.
