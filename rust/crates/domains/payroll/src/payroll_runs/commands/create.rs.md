> **Do not create this Rust file.** `open` in `registry.rs` does this. Reason and full list: [the folder page](../mod.rs.md). The rest of this page is kept as
> design history.

<!-- Independent scoped run creation review; planned design only, no implementation claimed. -->

# Ownership

This file owns bind exact authorized candidate run request and initial state.

# Does not own

This file does not own creating automatically from HR event or posting.

# Invariants

Appointment creation alone doesn't create payroll run; require independent scoped authorization.

# Integration

~~~text
Qualified payroll-specific request and Book scope
   ↓
Independent scoped run creation review
   ↓
Payroll run admission
~~~

# Scalability

Partition by scoped period/office authority.

# Determinism

Use original intent and expected configured scope.

# Resource safety

No automatic actions on employment events.

# Errors

RunPermissionMissing.

# Serialization

Retain candidate or created receipt under stable identity.

# Testing

**Proposed; NotRun.** Send appointment-only source, run count unchanged.
