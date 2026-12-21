# File companion: vendor_bill_posting.dart

**Exact source:** [apps/flutter/lib/features/payables/data/vendor_bill_posting.dart](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/apps/flutter/lib/features/payables/data/vendor_bill_posting.dart)

**Git blob:** `1cc77aa54ab173181fd0e7b15cfc23ef2a9dc194` · 4425 bytes · mode `100644`

**Profile and scope:** Flutter data/service. Scope applies to this pinned file only. [Implementation profiles](../../../../../../review/BATCH-106-PATH-READINESS-PROFILES.md).

The file identity and existing path are verified from the pinned Git tree; the assigned profile is a proposed boundary inferred from the path, not a source-level audit.

**Acceptance (NotRun):** Select the qualified and failed/unavailable case in the assigned profile. Before marking this file ready, record the precise callable/command, required input, unchanged legacy output, and independently observed effect or no-effect.

Preserve legacy behavior and existing public interfaces until explicitly replaced under a versioned compatibility plan. Report source drift, missing ownership or unclear file semantics as blocked readiness, not as an assumed success.

[Adjacent design](../../../../FLUTTER-DESIGN.md).


## Implementation upgrade

Require accepted vendor and bill identities with exact original currency amount and closing/request rate text; absence or mismatch of returned journal ID keeps posting unresolved, and a due date is a bill attribute not a settlement date.

## Proposed acceptance (NotRun)

Submit bill VB1 EUR100.000001 with user-supplied rate 1.234567 and due date D. Preserve original currency/rate and bill number in captured request. Simulate matching total but blank journal ID; require unresolved posting with no inference of payment on D.
