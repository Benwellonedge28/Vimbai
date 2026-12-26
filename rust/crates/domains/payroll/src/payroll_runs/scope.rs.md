> **Do not create this Rust file.** `BookScope` from the store is the scope, and every function takes it. Reason and full list: [the folder page](mod.rs.md). The rest of this page is kept as
> design history.

<!-- Verified payroll run ownership scope; planned design only, no implementation claimed. -->

# Ownership

This file owns record exact Book/work group/period scope and qualification.

# Does not own

This file does not own creating account or executing payroll.

# Invariants

Appointment scope alone isn't run authorization; independent run receipt and exact subject/approved revision.

# Integration

~~~text
Qualified run draft and approval refs
   ↓
Verified payroll run ownership scope
   ↓
Payroll review guard
~~~

# Scalability

Page authorized scoped run forms.

# Determinism

Pin Book and subject identity before status.

# Resource safety

Appointment isn't delegated payroll role.

# Errors

RunAuthorizationMissing.

# Serialization

Retain original qualifying source refs and current stage.

# Testing

**Proposed; NotRun.** Appointment-only fixture cannot qualify run posting.
