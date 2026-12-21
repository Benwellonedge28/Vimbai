<!-- Track appointment editions across expiry; planned design only, no implementation claimed. -->

# Ownership

This file owns track appointment editions across expiry for AppointmentRef, now-effective grant and recorded cut.

# Does not own

This file does not own rights grants, payment execution, physical operation, Accounting recognition or Ledger posting.

# Invariants

Former appointment cannot imply current access

# Integration

~~~text
Scoped AppointmentRef, now-effective grant and recorded cut
   ↓
Track appointment editions across expiry
   ↓
Authorized appointments review
~~~

# Scalability

Use indexed scoped appointments reads with bounded page resources at a frozen cut.

# Determinism

Freeze effect scope and canonical source edition; original inputs reproduce present result.

# Resource safety

Check audience grant before cross-record retrieval and suppress foreign record details.

# Errors

EvidenceMissing or RevisionConflict preserves prior appointments and history.

# Serialization

Versioned scope, AppointmentRef, now-effective grant and recorded cut, evidence cut and explicit qualification state.

# Testing

**Proposed; NotRun.** Original appointment remains historical while release blocked.
