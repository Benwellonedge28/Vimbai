# File companion: currencies.dart

## As built, 2026-12-27

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

Reads the currencies of the Book and the catalogue of all currencies, and adds one.

| Rule | Where it is tested |
| --- | --- |
| A currency whose decimal places the engine did not send says "decimal places not known". Until 2026-12-27 it was taken to have two | `test/features/banking/currencies_test.dart` |
| A currency that has ended says so, with the currency that came after it | same file |
| It reads and changes the money the Book keeps. The rate is sent as it was typed | `apps/flutter/test/features/banking/change_book_money_test.dart` |
| It reads where each currency is used | `apps/flutter/test/features/banking/currencies_test.dart` |
| It reads the notes and coins, and says where money that ended can be handed in | `apps/flutter/test/features/banking/currencies_test.dart` |
| A currency is found by its sign, another name or its digital form | `apps/flutter/test/features/banking/currencies_test.dart` |
| It sends a money of one's own with everything that was asked | `apps/flutter/test/features/banking/currencies_test.dart` |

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
