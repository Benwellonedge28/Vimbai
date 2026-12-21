<!-- Separate unapplied versus applied receipt; planned design only, no implementation claimed. -->

# Ownership

This file owns Exact application evidence.

# Does not own

This file does not own Moving funds.

# Invariants

Observed or verified but unapplied USD30 leaves open unchanged.

# Integration

~~~text
AR application receipt
   ↓
Separate unapplied versus applied receipt
   ↓
Accounting
~~~

# Scalability

Page applied effects.

# Determinism

Pin effective date.

# Resource safety

No duplicate use.

# Errors

ApplicationMissing.

# Serialization

Receipt, open item and result IDs.

# Testing

**Proposed; NotRun.** USD100 to USD70 only after admitted USD30.
