# File companion: currencies.dart

**Exact source:** [apps/flutter/lib/features/banking/data/currencies.dart](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/apps/flutter/lib/features/banking/data/currencies.dart)

**Git blob:** `eae514a39b60f3480753573660399244974a6912` · 5666 bytes · mode `100644`

**Profile and scope:** Flutter data/service. Scope applies to this pinned file only. [Implementation profiles](../../../../../../review/BATCH-106-PATH-READINESS-PROFILES.md).

The file identity and existing path are verified from the pinned Git tree; the assigned profile is a proposed boundary inferred from the path, not a source-level audit.

**Acceptance (NotRun):** Select the qualified and failed/unavailable case in the assigned profile. Before marking this file ready, record the precise callable/command, required input, unchanged legacy output, and independently observed effect or no-effect.

Preserve legacy behavior and existing public interfaces until explicitly replaced under a versioned compatibility plan. Report source drift, missing ownership or unclear file semantics as blocked readiness, not as an assumed success.

[Adjacent design](../../../../FLUTTER-DESIGN.md).


## Implementation upgrade

CurrencyBook accepts both list and currencies wrapper shapes, omits only explicitly inactive compatibility rows, and tests held codes case-insensitively. The upgraded owner-qualified decoder must distinguish an explicitly empty supported collection from an unsupported reply shape while retaining safe view-only behavior of the legacy decoder.

## Proposed acceptance (NotRun)

Decode [] and an object with currencies:[] as valid empty collections; decode an object with no currency collection as unqualified rather than verified empty. Decode active USD plus inactive EUR and prove holds('usd') is true while holds('EUR') is false and no new currency activation is invoked.
