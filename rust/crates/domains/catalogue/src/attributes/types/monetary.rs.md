<!-- Catalogue contract: monetary; planned design only, no implementation claimed. -->

# Ownership

This file owns Represent exact attribute Money.

# Does not own

This file does not own Price quote or FX conversion issuance.

# Invariants

Money metadata cannot reprice accepted quote

# Integration

~~~text
Common exact Money plus definition revision
   ↓
Catalogue contract: monetary
   ↓
Typed attribute storage
~~~

# Scalability

Bound decode by configured resources

# Determinism

Preserve currency and exact value across round-trip

# Resource safety

No implicit float or currency conversion

# Errors

Missing currency invalid

# Serialization

Decimal representation and explicit currency code

# Testing

**Proposed; NotRun.** USD10 retained while active metadata changes to USD12
