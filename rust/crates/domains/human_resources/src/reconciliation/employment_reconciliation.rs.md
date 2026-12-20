<!-- Offered vs operative employment verification; planned design only, no implementation claimed. -->

# Ownership

This file owns reconcile term scopes and independently accepted extensions.

# Does not own

This file does not own assuming pending continuation.

# Invariants

A proposed extension and prior effective end must remain different; pending successor not operative.

# Integration

~~~text
Original term and accepted extension evidence if any
   ↓
Offered vs operative employment verification
   ↓
Employment audit
~~~

# Scalability

Page all dated accepted term slices.

# Determinism

Pin original receipt date and effective boundary.

# Resource safety

Don't accept proposal-only worked time.

# Errors

EmploymentTermUnverified.

# Serialization

Persist operative and offered references distinctly.

# Testing

**Proposed; NotRun.** Verify old term remains operative with offered but unaccepted successor.
