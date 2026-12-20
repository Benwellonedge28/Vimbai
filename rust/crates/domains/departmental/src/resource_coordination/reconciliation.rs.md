<!-- Resource custody reconciliation result; planned design only, no implementation claimed. -->

# Ownership

This file owns compare independent request, issue and destination evidence.

# Does not own

This file does not own creating movement or accounting records.

# Invariants

10 requested, 7 dispatched, 6 accepted yields 1 outstanding transit and 3 not dispatched.

# Integration

~~~text
Original request and two Inventory proof stages
   ↓
Resource custody reconciliation result
   ↓
Department service dashboard
~~~

# Scalability

Stream disjoint exact parts.

# Determinism

Use consistent origin/destination cut and exact units.

# Resource safety

Unknown stages cannot be treated as 0.

# Errors

CoverageGap, CustodyMismatch.

# Serialization

Retain exact five role-based quantities.

# Testing

**Proposed; NotRun.** Assert the five numbers and no financial effect.
