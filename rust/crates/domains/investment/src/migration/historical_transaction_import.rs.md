<!-- Historical transaction import; planned design only, no implementation claimed. -->

# Ownership

This file owns Historical transaction import records and qualification only.

# Does not own

This file does not own Transfers, securities orders, regulated decisions, external submissions, authoritative ledger or scope mutations.

# Invariants

Retain original event, effective/recorded date and accepted corrections. Compare source and target issue identities in addition to counts, quantities and total.

# Integration

~~~text
Qualified investment identity, relevant dated owner data, existing measurement or scenario evidence
   ↓
Historical transaction import
   ↓
Authorized scoped administrative and advisory evidence consumers
~~~

# Scalability

Stream scoped source records at pinned cut, reporting incomplete coverage explicitly.

# Determinism

Pin exact values, evidence role, source revision, authorized scope, and deterministic key ordering.

# Resource safety

Use Safe Rust, checked resources and cooperative cancellation; scoped reads never authorize external writes.

# Errors

ScopeMismatch, EvidenceIncomplete, VersionConflict, or NotEvaluated.

# Serialization

Version original IDs, exact typed amounts, timestamp roles and outcome qualifiers.

# Testing

**Proposed; NotRun.** **Migration, query and reproducibility (NotRun).** With unchanged row counts and quantities, reassign one legacy holding to a wrong issue ID; reject cutover even if valuation totals match. Keep legacy wire values but qualify exact values only from explicit evidence. Authorization revocation interrupts resumed page without silently changing its population. Benchmark seeds, vintages and full expected results independently of elapsed time. Module-specific expected behavior: Retain original event, effective/recorded date and accepted corrections. Compare source and target issue identities in addition to counts, quantities and total.
