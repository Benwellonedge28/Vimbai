<!-- Catalogue contract: discontinuation; planned design only, no implementation claimed. -->

# Ownership

This file owns Publish discontinuation facts.

# Does not own

This file does not own Hard delete or inventory adjustment.

# Invariants

A discontinued offering remains historically resolvable

# Integration

~~~text
Qualified lifecycle decision
   ↓
Catalogue contract: discontinuation
   ↓
Catalogue readers and historical quotes
~~~

# Scalability

Write single revision event

# Determinism

Prior title and edition fixed

# Resource safety

No cascading archive deletion

# Errors

Invalid effectivity rejected

# Serialization

Action ID, reference and effective cut

# Testing

**Proposed; NotRun.** Find historical quote after discontinuation
