# File companion: customer_register.dart

**Exact source:** [apps/flutter/lib/features/invoicing/data/customer_register.dart](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/apps/flutter/lib/features/invoicing/data/customer_register.dart)

**Git blob:** `e66bcca0fcfcf4ed41460ac0d14a74fefea8fba1` · 4289 bytes · mode `100644`

**Profile and scope:** Flutter data/service. Scope applies to this pinned file only. [Implementation profiles](../../../../../../review/BATCH-106-PATH-READINESS-PROFILES.md).

The file identity and existing path are verified from the pinned Git tree; the assigned profile is a proposed boundary inferred from the path, not a source-level audit.

**Acceptance (NotRun):** Select the qualified and failed/unavailable case in the assigned profile. Before marking this file ready, record the precise callable/command, required input, unchanged legacy output, and independently observed effect or no-effect.

Preserve legacy behavior and existing public interfaces until explicitly replaced under a versioned compatibility plan. Report source drift, missing ownership or unclear file semantics as blocked readiness, not as an assumed success.

[Adjacent design](../../../../FLUTTER-DESIGN.md).


## Reconciled implementation contract: Customer register matching retains stable customer identity

### Ownership

This file owns Own the local Flutter customer register matching retains stable customer identity boundary without changing source calculations or established widget behavior for verified inputs.

### Does not own

This file does not own No platform authentication, remote requests, payment or ledger effects, access decisions, or financial interpretation.

### Invariants

The projection keys due and count by customerId and normalizes names for nameAlreadyTaken; normalized text collision is a review indicator, not proof that two customer IDs are one entity. Default zero due is qualified only with complete linked invoice coverage.

### Integration

~~~text
Synthetic distinct customer IDs, qualified invoice coverage and alias text
   ↓
Customer register matching retains stable customer identity
   ↓
Local customer summary and duplicate-name hint
~~~

### Scalability

Bound name checks and invoice coverage independently; no dedupe on an incomplete page.

### Determinism

Keep amounts by stable ID and use the existing whitespace/case normalization only for text match.

### Resource safety

Use bounded local fixture data, cooperative view cancellation where applicable, and no credentials, sensitive data or remote resources.

### Errors

Give the named read/decode/coverage state a typed unavailable or incompatible result; verified empty/zero remains distinct and a refusal changes no owner state.

### Serialization

Preserve customerId, due, invoice count and last billed date; add independent missing-history status.

### Testing

**Proposed; NotRun.** Supply two customer IDs with the same normalized name and an incomplete invoice page. Keep both identities and avoid qualified zero liability or an automatic merge.
