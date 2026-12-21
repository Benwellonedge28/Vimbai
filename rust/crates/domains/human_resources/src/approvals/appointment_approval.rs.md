<!-- Future appointment approval scope; planned design only, no implementation claimed. -->

# Ownership

This file owns preserve approval applying to exact offer and authority date.

# Does not own

This file does not own activating employment, payroll or access.

# Invariants

Accepting offer before start may advance application only; require separate operative receipt.

# Integration

~~~text
Versioned offer and approval receipt
   ↓
Future appointment approval scope
   ↓
Appointment workflow
~~~

# Scalability

Page by application scope and effective cut.

# Determinism

Bind selected terms and approval signature reference.

# Resource safety

No early state activation.

# Errors

ScopeMismatch, NotYetOperative.

# Serialization

Record approver ref and future start separately.

# Testing

**Proposed; NotRun.** Before start no active job/payline.
