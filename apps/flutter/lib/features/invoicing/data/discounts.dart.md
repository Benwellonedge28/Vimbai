# File companion: discounts.dart

**Exact source:** [apps/flutter/lib/features/invoicing/data/discounts.dart](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/apps/flutter/lib/features/invoicing/data/discounts.dart)

**Git blob:** `f5dfb1a639153a49422fe7e4060070c7761a4f0b` · 12289 bytes · mode `100644`

**Profile and scope:** Flutter data/service. Scope applies to this pinned file only. [Implementation profiles](../../../../../../review/BATCH-106-PATH-READINESS-PROFILES.md).

The file identity and existing path are verified from the pinned Git tree; the assigned profile is a proposed boundary inferred from the path, not a source-level audit.

**Acceptance (NotRun):** Select the qualified and failed/unavailable case in the assigned profile. Before marking this file ready, record the precise callable/command, required input, unchanged legacy output, and independently observed effect or no-effect.

Preserve legacy behavior and existing public interfaces until explicitly replaced under a versioned compatibility plan. Report source drift, missing ownership or unclear file semantics as blocked readiness, not as an assumed success.

[Adjacent design](../../../../FLUTTER-DESIGN.md).


## Reconciled implementation contract: Discount quote zero versus unqualified observation

### Ownership

This file owns Own the local Flutter discount quote zero versus unqualified observation boundary without changing source calculations or established widget behavior for verified inputs.

### Does not own

This file does not own No platform authentication, remote requests, payment or ledger effects, access decisions, or financial interpretation.

### Invariants

The model takesNothing if lines are empty or discount zero. Treat that flag as tentative presentation; missing rule coverage and an explicit zero discount on a qualified quote are distinct and neither issues an invoice.

### Integration

~~~text
Synthetic frozen quote and exact line-level evidence
   ↓
Discount quote zero versus unqualified observation
   ↓
Local quote explanation presentation
~~~

### Scalability

Use bounded rule/line references and report incomplete evaluation explicitly.

### Determinism

Use exact currency, quote edition and effective cutoff; a subsequent pricing edition does not alter a displayed frozen quote.

### Resource safety

Use bounded local fixture data, cooperative view cancellation where applicable, and no credentials, sensitive data or remote resources.

### Errors

Give the named read/decode/coverage state a typed unavailable or incompatible result; verified empty/zero remains distinct and a refusal changes no owner state.

### Serialization

Keep existing quote lines and exact discount fields; add separate evaluation grade rather than making zero carry meaning.

### Testing

**Proposed; NotRun.** Compare complete zero discount, omitted lines with nonzero amount, and incomplete rule inputs; only the complete zero quote may say no discount applies.
