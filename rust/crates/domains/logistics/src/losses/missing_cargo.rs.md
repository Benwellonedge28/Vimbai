<!-- Missing carton case; planned design only, no implementation claimed. -->

# Ownership

This file owns case-preserving mismatch evidence.

# Does not own

This file does not own writing off cargo or returning funds.

# Invariants

Missing carton opens a case only; accepted return is independently recorded.

# Integration

~~~text
Qualified shortage signal and optional return receipt
   ↓
Missing carton case
   ↓
Exception review
~~~

# Scalability

Page scoped observations by incident.

# Determinism

Freeze original dispatch lineage.

# Resource safety

No stock/financial effect from opening case.

# Errors

CaseOpen and ReturnUnverified.

# Serialization

Retain original shipment and independent return reference.

# Testing

**Proposed; NotRun.** Open case then add accepted return; original shipment and cash invariant.
