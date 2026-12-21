# File companion: accounting_models.g.dart

**Exact source:** [apps/flutter/lib/features/accounting/models/accounting_models.g.dart](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/apps/flutter/lib/features/accounting/models/accounting_models.g.dart)

**Git blob:** `3b0798e8b01af015ace713d1680ecec8f1c29f96` · 18283 bytes · mode `100644`

**Profile and scope:** Flutter generated. Scope applies to this pinned file only. [Implementation profiles](../../../../../../review/BATCH-106-PATH-READINESS-PROFILES.md).

The file identity and existing path are verified from the pinned Git tree; the assigned profile is a proposed boundary inferred from the path, not a source-level audit.

**Acceptance (NotRun):** Select the qualified and failed/unavailable case in the assigned profile. Before marking this file ready, record the precise callable/command, required input, unchanged legacy output, and independently observed effect or no-effect.

Preserve legacy behavior and existing public interfaces until explicitly replaced under a versioned compatibility plan. Report source drift, missing ownership or unclear file semantics as blocked readiness, not as an assumed success.

[Adjacent design](../../../../FLUTTER-DESIGN.md).


## Implementation upgrade

Generator parity is measured against the source annotations, not by manual modifications. JournalLine must emit account_number while JournalLineInDB and AccountUpdate retain their established camel-case wire keys. Debit and credit continue through exact-string codec and should not be coalesced with missing or malformed owner evidence in protected views.

## Proposed acceptance (NotRun)

Regenerate from accounting_models.dart in a clean workspace and compare serialized JournalLine, JournalLineInDB and AccountUpdate goldens. Assert account_number versus accountNumber by exact owner type, and an exact decimal string 12345678901234567890.000001 survives encode/decode unchanged in JournalLine. No manual changes to generated Dart are part of this upgrade.
