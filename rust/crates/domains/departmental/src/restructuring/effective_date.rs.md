<!-- Restructure effective timeline; planned design only, no implementation claimed. -->

# Ownership

This file owns qualify exact before/after identity scope dates.

# Does not own

This file does not own activating or moving outstanding obligations automatically.

# Invariants

Approved merge keeps prior postings and aliases; effective date alone cannot route unresolved items.

# Integration

~~~text
Approved restructuring timeline and exact mapping evidence
   ↓
Restructure effective timeline
   ↓
Department lifecycle view
~~~

# Scalability

Page versioned identity intervals.

# Determinism

Separate approved effective cut and applied fact time.

# Resource safety

No backdating historical owner updates.

# Errors

EffectiveScopeUnverified.

# Serialization

Store dates and admitted successor refs separately.

# Testing

**Proposed; NotRun.** Pass approved date without item mapping; item holder remains original.
