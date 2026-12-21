<!-- Toll settlement proof reference; planned design only, no implementation claimed. -->

# Ownership

This file owns qualify correct occurrence receipt when available.

# Does not own

This file does not own processing toll payment.

# Invariants

Qualified usage and USD2 charged without owner receipt remain unsettled; waiver requires independent matching exemption.

# Integration

~~~text
Usage, charge and optional scoped receipt
   ↓
Toll settlement proof reference
   ↓
Toll evidence view
~~~

# Scalability

Index authorized occurrence refs.

# Determinism

Match exact occurrence and currency.

# Resource safety

No inference from payment-shaped status.

# Errors

SettlementUnknown, WrongOccurrence.

# Serialization

Keep receipt separate from toll charge and waiver.

# Testing

**Proposed; NotRun.** Absent receipt shows USD2 charged only.
