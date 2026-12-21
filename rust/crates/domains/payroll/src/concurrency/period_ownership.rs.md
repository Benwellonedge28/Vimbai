<!-- Period-scope authoritative owner guard; planned design only, no implementation claimed. -->

# Ownership

This file owns qualify one owner for original and correction period.

# Does not own

This file does not own reallocating money or rewriting closed historical run.

# Invariants

Late USD20 candidate needs separate approved period; old USD240 period stays under original closed state.

# Integration

~~~text
Original period authority proof and correction proposal scope
   ↓
Period-scope authoritative owner guard
   ↓
Payroll admission guard
~~~

# Scalability

Index current authority by Book/period.

# Determinism

Pin active ownership epoch and date.

# Resource safety

Stale owner can't apply mutation.

# Errors

PeriodOwnerMismatch.

# Serialization

Keep original owner and approved correction references separate.

# Testing

**Proposed; NotRun.** Try old closed owner on later draft and reject.
