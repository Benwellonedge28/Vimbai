<!-- Qualified cross-rate composition; planned design only, no implementation claimed. -->

# Ownership

This file owns composition from explicitly compatible approved rate legs.

# Does not own

This file does not own currency policy or settlement.

# Invariants

Both legs need compatible directions, timestamps and authorized scope; no identity substitution for missing quotes

# Integration

~~~text
Qualified market quotes and conversion request
   ↓
Qualified cross-rate composition
   ↓
Valuation adapter
~~~

# Scalability

Index legs by cutoff with bounded pages

# Determinism

Freeze ordered evidence and exact arithmetic policy

# Resource safety

Guard invalid and zero divisor inputs

# Errors

UnavailableLeg, CoverageMismatch and InvalidRate differ

# Serialization

Ordered legs, exact derived rate, direction and timestamps

# Testing

**Proposed; NotRun.** A USD:ZWL quote cannot produce an unrelated cross rate when the second approved time-matched leg is missing.
