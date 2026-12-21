<!-- Preserve irregular maturity dates; planned design only, no implementation claimed. -->

# Ownership

This file owns versioned contractual maturity and due-date facts.

# Does not own

This file does not own automatic repayment.

# Invariants

Calendar policy and approved contractual dates override no implicit monthly assumption

# Integration

~~~text
Verified instrument terms
   ↓
Preserve irregular maturity dates
   ↓
Liability schedule
~~~

# Scalability

Read due dates by indexed dated blocks

# Determinism

Named date convention determines ordering and rollover

# Resource safety

Invalid term amendment leaves previous dates intact

# Errors

ScheduleDateConflict

# Serialization

InstrumentRef, schedule edition and date convention

# Testing

**Proposed; NotRun.** Three irregular installments remain dated as approved; legacy monthly view unchanged.
