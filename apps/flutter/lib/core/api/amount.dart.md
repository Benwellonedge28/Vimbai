# File companion: amount.dart

## As built, 2026-12-27

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

| Rule | Where it is tested, in `test/core/exact_amount_test.dart` |
| --- | --- |
| A whole number is read from its digits, however long | `a whole number past nine trillion is read digit for digit` |
| A figure with more than six decimal places is carried to six, half to even, and not shown as nothing | `a figure with more than six places is carried, never shown as nothing` |
| What a person types with more than six places is refused, not rounded | the tests of `tryParse` |
| An amount that was sent and is no figure is `unreadable`: not zero, not more or less than anything, and every total it is part of is unreadable. Until 2026-12-27 it was shown as 0.00 | the group `an amount that was sent and could not be read` |

`amountFromJson` still gives a `double`. It is for ratios and percentages only, never for money, and is null for one that cannot be read.

**Exact source:** [apps/flutter/lib/core/api/amount.dart](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/apps/flutter/lib/core/api/amount.dart)

**Git blob:** `a923b849dc3a0eda132b72eaf01c600593eecaf8` · 12507 bytes · mode `100644`

**Profile and scope:** Flutter model. Scope applies to this pinned file only. [Implementation profiles](../../../../../review/BATCH-106-PATH-READINESS-PROFILES.md).

**Pinned source observation:** Uses a typed representation with six decimal places and an explicitly floating conversion boundary.

**Per-file requirement:** Do not route authoritative money through a display float; qualify exact admitted native values and reject precision outside the selected compatible profile rather than implying arbitrary scale here.

**Acceptance (NotRun):** An admissible decimal string beyond reliable float precision survives local draft round-trip exactly; missing or invalid value never becomes a confirmed zero journal.

Preserve legacy behavior and existing public interfaces until explicitly replaced under a versioned compatibility plan. Report source drift, missing ownership or unclear file semantics as blocked readiness, not as an assumed success.

[Adjacent design](../../../FLUTTER-DESIGN.md).


## Reconciled implementation contract: Exact amount versus display fallback

### Ownership

This file owns Own the local Flutter exact amount versus display fallback boundary without changing source calculations or established widget behavior for verified inputs.

### Does not own

This file does not own No platform authentication, remote requests, payment or ledger effects, access decisions, or financial interpretation.

### Invariants

The legacy display converter returns double zero on null, unsupported type, or unparsable text; ExactAmount.tryParse preserves six-place exact digits, rejects non-zero excess precision, and normalizes signed zero. A qualified accounting display must not promote the legacy fallback into known zero.

### Integration

~~~text
Synthetic exact decimal and representation grade
   ↓
Exact amount versus display fallback
   ↓
Ledger or statement presentation consuming exact text
~~~

### Scalability

Budget parsing by input length without silently shortening precision.

### Determinism

Pin accepted decimal syntax, scale and input representation; locale grouping is display only.

### Resource safety

Use bounded local fixture data, cooperative view cancellation where applicable, and no credentials, sensitive data or remote resources.

### Errors

Give the named read/decode/coverage state a typed unavailable or incompatible result; verified empty/zero remains distinct and a refusal changes no owner state.

### Serialization

Keep fallback converter behavior for legacy display; keep exact decimal strings and unavailable state separate.

### Testing

**Proposed; NotRun.** Compare null, malformed text, true zero, -0, 123456789012345678901.550001, and a value with non-zero seventh fractional digit. Only valid zero is verified zero and accepted large decimals round-trip.
