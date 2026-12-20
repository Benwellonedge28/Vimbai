<!-- Accounting accounts chart of accounts scoped read; planned design only, no implementation claimed. -->

# Ownership

This file owns chart of accounts response projection and explicit completeness. The pinned owner design declares `src/endpoints/accounting/accounts/chart_of_accounts.rs` at line 1291.

# Does not own

This file does not own production mutations, financial recommendations, domain authority or settlement.

# Invariants

Present chart edition and classification without promoting a draft chart.

# Integration

~~~text
Synthetic typed source records pinned to an edition
   ↓
Accounting accounts chart of accounts scoped read
   ↓
API reader and proposed qualification fixture
~~~

# Scalability

Bound response work and retain a scoped continuation when applicable.

# Determinism

Freeze scope, observation cutoff and source edition for the isolated comparison.

# Resource safety

Use local synthetic records and safe Rust; route no writes or external effects.

# Errors

Distinguish unsupported, missing evidence, incomplete, and observed state.

# Serialization

Carry stable scoped references, source edition and explicit result status; preserve exact values when present.

# Testing

**Proposed; NotRun.** Read the chart at revision A when revision B has an unapproved reclassification; retain A's display classes.
