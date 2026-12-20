<!-- Accepted-unit freight basis; planned design only, no implementation claimed. -->

# Ownership

This file owns qualify exact charge candidate.

# Does not own

This file does not own issuing invoice, settlement or posting.

# Invariants

USD2/unit times seven accepted yields USD14 draft basis; ten dispatched cannot yield USD20.

# Integration

~~~text
Qualified rate and destination acceptance
   ↓
Accepted-unit freight basis
   ↓
Billing review
~~~

# Scalability

Aggregate by qualified exact line scope.

# Determinism

Pin rate basis, currency and acceptance cut.

# Resource safety

Unknown rate/quantity blocks candidate.

# Errors

BasisUnavailable and UnitMismatch.

# Serialization

Store accepted evidence IDs and amount as exact Money.

# Testing

**Proposed; NotRun.** Check USD14 but no issued, paid or posted evidence.
