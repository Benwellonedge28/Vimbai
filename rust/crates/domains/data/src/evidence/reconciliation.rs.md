<!-- Scoped reconciliation receipts; planned design only, no implementation claimed. -->

# Ownership

This file owns scoped reconciliation receipts at a scoped read cut.

# Does not own

This file does not own actual delivery, source mutation, payment or permission issuance.

# Invariants

Equal totals remain insufficient if one expected record lineage edge differs.

# Integration

~~~text
Qualified data owner evidence
   ↓
Scoped reconciliation receipts
   ↓
Authorized reviewer or projection reader
~~~

# Scalability

Read scoped reconciliation entries through stable indexed pages without widening query scope.

# Determinism

Pin evidence cut, owner IDs and applicable edition before reproducing scoped reconciliation receipts.

# Resource safety

Present incomplete or revoked results without exposing source metadata or changing owner state.

# Errors

IncompleteReconciliationEvidence, WrongScope.

# Serialization

Encode immutable owner references, observation cut and typed evidence state separately from display values.

# Testing

**Proposed; NotRun.** Synthetic: Equal totals remain insufficient if one expected record lineage edge differs. Confirm no external send or owner mutation.
