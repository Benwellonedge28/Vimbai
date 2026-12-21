<!-- Approved, committed and deployed capital evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns capital stage view backed by independent owners.

# Does not own

This file does not own approving budget, executing payments or certifying benefits.

# Invariants

Aggregate approved, committed, and verified deployed amounts separately by scoped project, time and currency. Distinct source receipts bind each stage. A later verified deployment never backfills a missing approved commitment or proves realized returns.

# Integration

~~~text
Budget, contract and cash evidence owners
   ↓
Approved, committed and deployed capital evidence
   ↓
Project investment report
~~~

# Scalability

Page exact source lineages at one reporting cut, preserving incomplete stages.

# Determinism

Pin agreement and budget editions; replay uses durable evidence identity.

# Resource safety

No movement, no assumed receipts and no unauthorized project disclosure.

# Errors

MissingStageEvidence, CurrencyMismatch, CrossProjectLink.

# Serialization

Project, cut and stage refs plus exact independent balances and coverage.

# Testing

**Proposed; NotRun.** 1000 approved, 600 committed, 400 deployed: show all three separately; no realized benefit implied.
