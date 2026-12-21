<!-- Personal Basic boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns mapping Personal Basic to documented local recordkeeping capabilities.

# Does not own

This file does not own setting actor access, enforcing storage backends or Household offers.

# Invariants

Personal Basic excludes managed cloud storage, budgeting and analysis; authorized local records remain available.

# Integration

~~~text
Active Personal profile and tier evidence
   ↓
Personal Basic boundary
   ↓
Plan projection
~~~

# Scalability

Evaluate scoped feature mapping without scanning other plans.

# Determinism

Freeze Personal edition and entitlement evaluation time.

# Resource safety

Return only scoped profile offers; do not gate local records on managed services.

# Errors

UnresolvedTier and WrongProfile are distinct.

# Serialization

Persist Book profile, tier edition and capability flags.

# Testing

**Proposed; NotRun.** Switch from Household to Personal Basic; no Household price, budgeting or cloud backup is offered.
