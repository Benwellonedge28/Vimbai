# File companion: take_payment_in_test.dart

**Exact source:** [apps/flutter/test/features/invoicing/take_payment_in_test.dart](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/apps/flutter/test/features/invoicing/take_payment_in_test.dart)

**Git blob:** `f3fe9ff421172f63cef8a579da84125a00061cef` · 6404 bytes · mode `100644`

**Profile and scope:** Flutter tests. Scope applies to this pinned file only. [Implementation profiles](../../../../../review/BATCH-106-PATH-READINESS-PROFILES.md).

The file identity and existing path are verified from the pinned Git tree; the assigned profile is a proposed boundary inferred from the path, not a source-level audit.

**Acceptance (NotRun):** Select the qualified and failed/unavailable case in the assigned profile. Before marking this file ready, record the precise callable/command, required input, unchanged legacy output, and independently observed effect or no-effect.

Preserve legacy behavior and existing public interfaces until explicitly replaced under a versioned compatibility plan. Report source drift, missing ownership or unclear file semantics as blocked readiness, not as an assumed success.

[Adjacent design](../../../FLUTTER-DESIGN.md).


## Implementation upgrade

Display selected receiving account separately from independently applied funds and avoid a posted label solely from outbound request fields.

## Proposed acceptance (NotRun)

Using existing account fixture CB-002 and exact 455.00, return accepted without authoritative application. Assert account and exact amount remain shown, but no posted or settled receipt appears.
