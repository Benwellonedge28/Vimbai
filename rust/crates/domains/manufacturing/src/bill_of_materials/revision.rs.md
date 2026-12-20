<!-- Ordinary BOM version pin; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative linkage to approved ordinary goods BOM edition.

# Does not own

This file does not own physical design parameters.

# Invariants

Released work references exact approved BOM edition.

# Integration

~~~text
Engineering approvals
   ↓
Ordinary BOM version pin
   ↓
Work plan reviewer
~~~

# Scalability

Index edition by stable chain.

# Determinism

Never resolve against latest edition reflexively.

# Resource safety

Missing past version blocks replay.

# Errors

BOMEditionMissing, RevisionMismatch.

# Serialization

Record immutable edition reference.

# Testing

**Proposed; NotRun.** Plan on A from V1 remains on A when V2 records B.
