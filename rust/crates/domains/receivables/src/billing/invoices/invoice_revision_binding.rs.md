<!-- Keep prior accepted basis; planned design only, no implementation claimed. -->

# Ownership

This file owns Versioned snapshot linkage.

# Does not own

This file does not own Retroactive price edits.

# Invariants

A changed contract rate cannot alter prior accepted invoice absent explicit correction authority.

# Integration

~~~text
Invoice revision evidence
   ↓
Keep prior accepted basis
   ↓
Open items
~~~

# Scalability

Page version history.

# Determinism

Pin effective revision.

# Resource safety

No historical replacement.

# Errors

RevisionMismatch.

# Serialization

Original and successor edition refs.

# Testing

**Proposed; NotRun.** Amended rate does not change prior AR.
