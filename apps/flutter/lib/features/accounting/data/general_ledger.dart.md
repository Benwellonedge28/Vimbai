# File companion: general_ledger.dart

## As built, 2026-12-27

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

| Rule | Where it is tested |
| --- | --- |
| Each account carries what the business did there over the period, without the entry that closes a year. It is unknown when the engine does not say | `each line is compared with what its account did` in `test/features/budgeting/budget_comparison_test.dart` |

**Exact source:** [apps/flutter/lib/features/accounting/data/general_ledger.dart](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/apps/flutter/lib/features/accounting/data/general_ledger.dart)

**Git blob:** `8a4e33bbd7568bfff7909c7f3422f7a0d92c26a1` · 5695 bytes · mode `100644`

**Profile and scope:** Flutter data/service. Scope applies to this pinned file only. [Implementation profiles](../../../../../../review/BATCH-106-PATH-READINESS-PROFILES.md).

The file identity and existing path are verified from the pinned Git tree; the assigned profile is a proposed boundary inferred from the path, not a source-level audit.

**Acceptance (NotRun):** Select the qualified and failed/unavailable case in the assigned profile. Before marking this file ready, record the precise callable/command, required input, unchanged legacy output, and independently observed effect or no-effect.

Preserve legacy behavior and existing public interfaces until explicitly replaced under a versioned compatibility plan. Report source drift, missing ownership or unclear file semantics as blocked readiness, not as an assumed success.

[Adjacent design](../../../../FLUTTER-DESIGN.md).


## Batch 107 readiness rider: Bind paginated rows to one original ledger cut

[Review scope](../../../../../../review/BATCH-107-MOBILE-IMPLEMENTATION-PACKET.md). Existing design and scoped repository observations reconciled in this mobile implementation packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `8a4e33bbd7568bfff7909c7f3422f7a0d92c26a1`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Accounting read adapter

**Typed input and preconditions:** Scope, snapshot Cut, exact lines, stable IDs and pagination cursor; pinned defaults omitted lists/counters.

**Required result:** Show explicit coverage and stable exact pagination only if every page bound to same cut

**Failure/no-effect boundary:** Missing/incomplete rows cannot qualify empty; no joined totals across cuts

**Acceptance cases (NotRun):**

- B107-24-A: Large exact amount remains exact through same-cut pagination
- B107-24-B: Missing page prevents certified empty or totals


## Reconciled implementation contract: Ledger report count completeness

### Ownership

This file owns Own the local Flutter ledger report count completeness boundary without changing source calculations or established widget behavior for verified inputs.

### Does not own

This file does not own No platform authentication, remote requests, payment or ledger effects, access decisions, or financial interpretation.

### Invariants

GeneralLedgerReport decoding defaults missing arrays and counts to empty and zero and filters non-map account entries. Qualified totals and summary counts need independent same-cut completeness; malformed/dropped data must not quietly certify zero.

### Integration

~~~text
Synthetic owner report map and read-coverage state
   ↓
Ledger report count completeness
   ↓
Ledger report projection and metadata readers
~~~

### Scalability

Page account and row coverage independently while preserving stable cutoff.

### Determinism

Freeze report dates and revision, and distinguish missing dates from all-time scope.

### Resource safety

Use bounded local fixture data, cooperative view cancellation where applicable, and no credentials, sensitive data or remote resources.

### Errors

Give the named read/decode/coverage state a typed unavailable or incompatible result; verified empty/zero remains distinct and a refusal changes no owner state.

### Serialization

Preserve existing JSON keys and exact amounts; attach decode and coverage states without changing legacy compatibility.

### Testing

**Proposed; NotRun.** Compare explicit zero counts and complete arrays with absent counts and one non-map account; only complete valid payload may qualify both counts and report coverage.
