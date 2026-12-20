<!-- Original reservation receipt; planned design only, no implementation claimed. -->

# Ownership

This file owns referencing durable budget reservation outcome from original intent.

# Does not own

This file does not own allocating more authority or proof of payment.

# Invariants

Concurrent reservations cannot overbook available authority. A lost reply resolves original receipt without creating another reservation.

# Integration

~~~text
Scoped request and budget-control owner result
   ↓
Original reservation receipt
   ↓
Expenditure planner
~~~

# Scalability

Index and page by fiscal scope.

# Determinism

Pin expected allotment version and original ID.

# Resource safety

Do not treat receipt lookup as an additional reservation.

# Errors

BudgetUnavailable, StaleAuthority and OutcomeUnknown differ.

# Serialization

Persist amount, allotment, original operation and owner receipt.

# Testing

**Proposed; NotRun.** Two concurrent USD60 requests under USD100 permit at most one; lost success resolves once.
