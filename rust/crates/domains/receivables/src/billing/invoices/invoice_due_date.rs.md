<!-- Distinguish known due date from unknown; planned design only, no implementation claimed. -->

# Ownership

This file owns Date provenance.

# Does not own

This file does not own Writing off age.

# Invariants

Source date policy version and qualified calendar required; omission does not mean current or zero.

# Integration

~~~text
Issued due-date facts
   ↓
Distinguish known due date from unknown
   ↓
Ageing
~~~

# Scalability

Page scoped items.

# Determinism

Pin due-date act.

# Resource safety

No fallback without label.

# Errors

DateUnqualified.

# Serialization

Source date and policy marker.

# Testing

**Proposed; NotRun.** Missing last page cannot report zero overdue.
