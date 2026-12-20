<!-- Effective extension assurance; planned design only, no implementation claimed. -->

# Ownership

This file owns qualify term successor on admission.

# Does not own

This file does not own creating worked-time, payroll or access.

# Invariants

Unaccepted extension proposal leaves prior fixed-term end operative.

# Integration

~~~text
Old operative term and candidate acceptance evidence
   ↓
Effective extension assurance
   ↓
Employment interval projection
~~~

# Scalability

Read affected intervals by worker scope.

# Determinism

Bind exact terms and qualified effective dates.

# Resource safety

No scheduling eligibility from pending proposal.

# Errors

PendingAcceptance and TermsMismatch.

# Serialization

Serialize old end, proposal and optional successor receipt separately.

# Testing

**Proposed; NotRun.** Later time after old end stays unqualified while acceptance absent.
