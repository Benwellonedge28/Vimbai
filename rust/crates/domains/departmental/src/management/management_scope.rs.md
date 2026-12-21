<!-- No implied administrative permission; planned design only, no implementation claimed. -->

# Ownership

This file owns qualify exact managerial responsibility and approval authority separately.

# Does not own

This file does not own granting Security or Payroll rights.

# Invariants

Appointment or matrix responsibility isn't unrelated scope permission; delegated approved amount/action still specific and revocable.

# Integration

~~~text
Original role appointment and explicitly delegated intent
   ↓
No implied administrative permission
   ↓
Authority check
~~~

# Scalability

Validate legal/Book scope before details.

# Determinism

Pin original grant constraints and expiry.

# Resource safety

No stored generic role authorization fallback.

# Errors

ApprovalScopeDenied.

# Serialization

Keep manager scope and delegation as separate authorities.

# Testing

**Proposed; NotRun.** Job title never allows protected payroll action without proof.
