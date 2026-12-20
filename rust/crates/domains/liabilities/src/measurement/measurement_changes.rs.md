<!-- Record lease measurement change separately; planned design only, no implementation claimed. -->

# Ownership

This file owns typed proposal links to current carrying basis and approved change.

# Does not own

This file does not own asset and Ledger mutation.

# Invariants

Require matched term revision and attributable basis; new proposed amount leaves old edition intact

# Integration

~~~text
Lease change and valuation owners
   ↓
Record lease measurement change separately
   ↓
Authorized Accounting reviewer
~~~

# Scalability

Store change events, not duplicated full histories

# Determinism

Fixed measurement cut and exact Money arithmetic

# Resource safety

Missing valuation blocks proposal only

# Errors

ValuationUnavailable with prior basis readable

# Serialization

LiabilityId, prior/candidate basis, owner refs

# Testing

**Proposed; NotRun.** USD1000 less verified USD300 gives USD700 proposal; no asset update inferred.
