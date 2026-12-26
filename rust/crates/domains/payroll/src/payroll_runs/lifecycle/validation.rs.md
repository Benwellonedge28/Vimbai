> **Do not create this Rust file.** `input_snapshot.rs` does this. Reason and full list: [the folder page](../mod.rs.md). The rest of this page is kept as
> design history.

<!-- Run validation of exact worker evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns qualify complete compatible original workload/approval refs.

# Does not own

This file does not own creating financial execution instruction.

# Invariants

Matching hours cannot substitute assignment mismatch; blocked incomplete evidence not zero.

# Integration

~~~text
Qualified HR input snapshot and approval evidence
   ↓
Run validation of exact worker evidence
   ↓
Payroll calculation gate
~~~

# Scalability

Validate page coverage and exact scope keys.

# Determinism

Pin validation cut and assignment version.

# Resource safety

No arithmetic-only shortcut.

# Errors

InputScopeMismatch, CoverageGap.

# Serialization

Keep qualified and rejected inputs separately.

# Testing

**Proposed; NotRun.** Equal aggregate wrong assignment stays invalid.
