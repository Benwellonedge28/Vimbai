> **Built 2026-12-26.** What the code does, its rules and its tests are on [the folder page](mod.rs.md). The rest of this page is the earlier design and
> asks for more than is built.

<!-- Totals basis is approved evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns compute exact covered approved quantities/amounts from frozen run input.

# Does not own

This file does not own closing payroll or posting.

# Invariants

Eight scheduled doesn't authorize using eight—the approved seven controls frozen total.

# Integration

~~~text
Exact approved time snapshot and qualified rate refs
   ↓
Totals basis is approved evidence
   ↓
Run review
~~~

# Scalability

Stream covered worker entries without partial-complete label.

# Determinism

Calculate exact quantity and Money at original cut.

# Resource safety

Absent rates/time remain incomplete not zero.

# Errors

TotalCoverageGap, RateUnverified.

# Serialization

Track original approved inputs and totals by role.

# Testing

**Proposed; NotRun.** Approved seven, schedule eight; snapshot total uses seven.
