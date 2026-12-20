<!-- Stage proposed posting without claiming commit; planned design only, no implementation claimed. -->

# Ownership

This file owns candidate Accounting handoff bound to scoped intent.

# Does not own

This file does not own Accounting recognition or Ledger execution.

# Invariants

Cash-paid text and journal description are not authorization or durable evidence

# Integration

~~~text
Equity financial evidence boundary
   ↓
Stage proposed posting without claiming commit
   ↓
Accounting reviewer
~~~

# Scalability

Queue bounded immutable references

# Determinism

Intent digest binds exact scope and numbers

# Resource safety

Never dispatch a transfer or mark posted

# Errors

PostingEvidenceMissing

# Serialization

IntentId, policy revision, Money and provenance refs

# Testing

**Proposed; NotRun.** USD100 legacy paid with USD60 verified leaves USD40 open; no post confirmed.
