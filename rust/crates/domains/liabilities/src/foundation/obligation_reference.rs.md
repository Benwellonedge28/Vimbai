<!-- Tie bill and accrual to an underlying obligation; planned design only, no implementation claimed. -->

# Ownership

This file owns validated obligation source references.

# Does not own

This file does not own invoice admission or journal posting.

# Invariants

Matching amount is insufficient to establish same obligation; link accepted service plus supplier and contract lineage

# Integration

~~~text
Service acceptance and Payables
   ↓
Tie bill and accrual to an underlying obligation
   ↓
Accrual reconciliation projection
~~~

# Scalability

Index original obligation and downstream bill edges

# Determinism

Canonical source keys and scoped supplier revision

# Resource safety

Missing owner evidence leaves unresolved edge

# Errors

ObligationLinkUnconfirmed

# Serialization

Scoped obligation, supplier, service and billed evidence IDs

# Testing

**Proposed; NotRun.** USD80 invoice against same USD100 acceptance leaves USD20 unbilled, not USD180 combined.
