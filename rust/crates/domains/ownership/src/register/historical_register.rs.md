<!-- Read historic ownership without replaying writes; planned design only, no implementation claimed. -->

# Ownership

This file owns immutable cut-bound historic ownership projection.

# Does not own

This file does not own current authorization mutation or report restatement.

# Invariants

Reading prior edition can neither reactivate revoked rights nor replay original transfer

# Integration

~~~text
Historical register events
   ↓
Read historic ownership without replaying writes
   ↓
Authorized historic review
~~~

# Scalability

Stream exact edition and bounded pages

# Determinism

Freeze effective and recorded cutoff and stable ID order

# Resource safety

Recheck read grant; do not reauthorize mutation

# Errors

HistoricalCutUnavailable

# Serialization

Cut token, owner scope and immutable evidence IDs

# Testing

**Proposed; NotRun.** Backdated correction shows distinct restated output while original cut remains unchanged.
