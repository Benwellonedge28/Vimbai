# File companion: customer_register_page.dart

**Exact source:** [apps/flutter/lib/features/invoicing/presentation/customer_register_page.dart](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/apps/flutter/lib/features/invoicing/presentation/customer_register_page.dart)

**Git blob:** `9f60e003d58e02ed083215ed34e0453b3038e65e` · 14157 bytes · mode `100644`

**Profile and scope:** Flutter presentation. Scope applies to this pinned file only. [Implementation profiles](../../../../../../review/BATCH-106-PATH-READINESS-PROFILES.md).

The file identity and existing path are verified from the pinned Git tree; the assigned profile is a proposed boundary inferred from the path, not a source-level audit.

**Acceptance (NotRun):** Select the qualified and failed/unavailable case in the assigned profile. Before marking this file ready, record the precise callable/command, required input, unchanged legacy output, and independently observed effect or no-effect.

Preserve legacy behavior and existing public interfaces until explicitly replaced under a versioned compatibility plan. Report source drift, missing ownership or unclear file semantics as blocked readiness, not as an assumed success.

[Adjacent design](../../../../FLUTTER-DESIGN.md).


## Reconciled implementation contract: Customer register status preserves invoice scope and display-name collisions

### Ownership

This file owns Own the local Flutter customer register status preserves invoice scope and display-name collisions boundary without changing source calculations or established widget behavior for verified inputs.

### Does not own

This file does not own No platform authentication, remote requests, payment or ledger effects, access decisions, or financial interpretation.

### Invariants

The view uses register.isEmpty and counts owing rows by nonzero amount, retaining fallback last-billed text. Display names and activity labels cannot stand in for protected stable customer/Book identity or prove all invoices have been read.

### Integration

~~~text
Synthetic customer register records with exact amounts and scoped coverage
   ↓
Customer register status preserves invoice scope and display-name collisions
   ↓
Flutter customer register and status badges
~~~

### Scalability

Bound local list rows and retain explicit partial status.

### Determinism

Fix Book and snapshot cut and compare original scoped customer IDs when names match.

### Resource safety

Use bounded local fixture data, cooperative view cancellation where applicable, and no credentials, sensitive data or remote resources.

### Errors

Give the named read/decode/coverage state a typed unavailable or incompatible result; verified empty/zero remains distinct and a refusal changes no owner state.

### Serialization

Keep existing amounts and last-billed field untouched; qualify owed badges separately from legacy list labels.

### Testing

**Proposed; NotRun.** Show two synthetic rows with the same name and different customer IDs, one owing owner-backed data and one missing invoices; distinct badges remain and no record gets merged.
