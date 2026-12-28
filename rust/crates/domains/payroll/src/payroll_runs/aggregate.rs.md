> **Do not create this Rust file.** The run record written by `registry.rs` is the aggregate. Reason and full list: [the folder page](mod.rs.md). The rest of this page is kept as
> design history.

<!-- Exact independent run gross and adjustment; planned design only, no implementation claimed. -->

# Ownership

This file owns read frozen period aggregate and separately qualified successor adjustment.

# Does not own

This file does not own submitting funds or posting.

# Invariants

24×USD10=USD240 stays original and +2×USD10=USD20 proposed separately.

# Integration

~~~text
Qualified calculations with original run refs
   ↓
Exact independent run gross and adjustment
   ↓
Payroll review view
~~~

# Scalability

Aggregate disjoint inputs by same authorized cut.

# Determinism

Use exact Money, versions and receipt identities.

# Resource safety

Partial input can't qualify whole totals.

# Errors

CoverageIncomplete.

# Serialization

Store original and delta amounts in separate roles.

# Testing

**Proposed; NotRun.** Inspect 240 original plus 20 proposal with no finance effects.
