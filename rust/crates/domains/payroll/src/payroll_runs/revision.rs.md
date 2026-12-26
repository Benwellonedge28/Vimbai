> **Built 2026-12-26.** What the code does, its rules and its tests are on [the folder page](mod.rs.md). The rest of this page is the earlier design and
> asks for more than is built.

<!-- Run revision separates correction; planned design only, no implementation claimed. -->

# Ownership

This file owns preserve original finalized run and linkage to later revision proposal.

# Does not own

This file does not own rewriting prior run due to changed hours.

# Invariants

Original USD240 stable even when separately admitted +2 hour evidence is present.

# Integration

~~~text
Closed run, correction request and date basis
   ↓
Run revision separates correction
   ↓
Payroll version registry
~~~

# Scalability

Page historical and correction lineage scoped by run.

# Determinism

Compare expected revision and immutable closed-state flag.

# Resource safety

No update-in-place for finalized gross.

# Errors

ClosedRunImmutable.

# Serialization

Store original and correction source/amount references.

# Testing

**Proposed; NotRun.** Late hours only affect approved successor correction path.
