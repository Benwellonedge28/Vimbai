<!-- Full and incremental equivalence; planned design only, no implementation claimed. -->

# Ownership

This file owns qualify schedule projection for exact version and inputs.

# Does not own

This file does not own changing work release status.

# Invariants

A2 then B3 yields5 in both full rebuild and eligible incremental evaluation.

# Integration

~~~text
Pinned graph and approved calendar
   ↓
Full and incremental equivalence
   ↓
Schedule read model
~~~

# Scalability

Validate affected descendants under bounded budget.

# Determinism

Use deterministic graph order and exact units.

# Resource safety

Partial calculations cannot qualify complete result.

# Errors

CoverageIncomplete, RebuildMismatch.

# Serialization

Store schedule edition and method/coverage proof.

# Testing

**Proposed; NotRun.** Compare incremental and full outputs at same cut.
