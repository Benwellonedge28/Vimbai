<!-- Catalogue membership; planned design only, no implementation claimed. -->

# Ownership

This file owns Explicit membership by stable offering key.

# Does not own

This file does not own Offering identity issuance or quote mutation.

# Invariants

Renaming cannot make a foreign same-name listing a member

# Integration

~~~text
Scoped catalogue and offering revisions
   ↓
Catalogue membership
   ↓
Catalogue views
~~~

# Scalability

Page immutable memberships at named cut

# Determinism

Sort by stable key not display label

# Resource safety

Never emit inaccessible item identities

# Errors

Unknown reference distinct from inactive member

# Serialization

Versioned catalogue key, offering key and relation revision

# Testing

**Proposed; NotRun.** Alias collision in another catalogue leaves history unchanged
