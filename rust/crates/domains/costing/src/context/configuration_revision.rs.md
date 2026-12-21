<!-- Cost migration mapping parity; planned design only, no implementation claimed. -->

# Ownership

This file owns pinned source-to-target mapping edition for cutover.

# Does not own

This file does not own changing original histories or opening write routes.

# Invariants

Equal sums insufficient: check exact job-to-source crosswalk before routing

# Integration

~~~text
Migration owner and immutable source view
   ↓
Cost migration mapping parity
   ↓
Cost cutover review
~~~

# Scalability

page scoped rows with complete identity coverage

# Determinism

pin crosswalk edition and expected cut

# Resource safety

retain old route if any identity disagrees

# Errors

CrosswalkMismatch, CoverageIncomplete

# Serialization

source and target cut plus mapping revision

# Testing

**Proposed; NotRun.** Two equal totals with swapped job source refs block cutover.
