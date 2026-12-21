<!-- Indirect portfolio membership lineage; planned design only, no implementation claimed. -->

# Ownership

This file owns bind programme-to-project membership paths.

# Does not own

This file does not own authorizing funding or double-counting facts.

# Invariants

Direct plus programme link to same project retains both links but one underlying fact contribution.

# Integration

~~~text
Authorized programme association and stable project identity
   ↓
Indirect portfolio membership lineage
   ↓
Portfolio consolidation
~~~

# Scalability

Stream memberships under one period.

# Determinism

Dedup by original accepted fact identity, not membership label.

# Resource safety

Membership conveys no funding authority.

# Errors

MembershipScopeMismatch.

# Serialization

Retain direct/indirect links and one contribution ID.

# Testing

**Proposed; NotRun.** Dual membership gives one accepted fact and no funding.
