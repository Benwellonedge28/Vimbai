<!-- Sovereign debt counterparty cut-off parity; planned design only, no implementation claimed. -->

# Ownership

This file owns checking original loan and counterparty relationship against a frozen fiscal snapshot.

# Does not own

This file does not own posting consolidation or rewriting either ledger.

# Invariants

Equal totals do not qualify a swapped counterparty. Ineligible lines are withheld from elimination.

# Integration

~~~text
Frozen loan register and independently scoped owner snapshots
   ↓
Sovereign debt counterparty cut-off parity
   ↓
Consolidation reviewer
~~~

# Scalability

Stream keyed snapshots and isolate mismatches.

# Determinism

Pin cutoffs and immutable loan/counterparty IDs.

# Resource safety

Keep source ledgers read-only and avoid broad disclosure.

# Errors

WrongCounterparty, CoverageIncomplete and Overlap differ.

# Serialization

Store source and target scoped refs with match disposition.

# Testing

**Proposed; NotRun.** Equal total after swapped loan counterparties blocks elimination and changes no ledger.
