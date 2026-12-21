# File companion: purchase_posting.dart

**Exact source:** [apps/flutter/lib/features/payables/data/purchase_posting.dart](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/apps/flutter/lib/features/payables/data/purchase_posting.dart)

**Git blob:** `101e3ea9592d3584e6836dda387da976db41c66e` · 5175 bytes · mode `100644`

**Profile and scope:** Flutter data/service. Scope applies to this pinned file only. [Implementation profiles](../../../../../../review/BATCH-106-PATH-READINESS-PROFILES.md).

The file identity and existing path are verified from the pinned Git tree; the assigned profile is a proposed boundary inferred from the path, not a source-level audit.

**Acceptance (NotRun):** Select the qualified and failed/unavailable case in the assigned profile. Before marking this file ready, record the precise callable/command, required input, unchanged legacy output, and independently observed effect or no-effect.

Preserve legacy behavior and existing public interfaces until explicitly replaced under a versioned compatibility plan. Report source drift, missing ownership or unclear file semantics as blocked readiness, not as an assumed success.

[Adjacent design](../../../../FLUTTER-DESIGN.md).


## Implementation upgrade

PurchasePostingService sends a stock-purchase reference with optional discount, tax and due date, and receives a journal ID. A journal receipt proves only financial posting; do not label inventory acceptance, supplier settlement or physical delivery without separate typed evidence.

## Proposed acceptance (NotRun)

Send order O12 with gross USD100, approved discount USD5 and due date D. A valid matching journal receipt qualifies O12's financial posting; with no warehouse or cash evidence both stock accepted and supplier paid remain unconfirmed.
