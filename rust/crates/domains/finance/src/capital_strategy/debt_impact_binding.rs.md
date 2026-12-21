<!-- Separate model debt effect from verified liabilities; planned design only, no implementation claimed. -->

# Ownership

This file owns Actual and scenario roles.

# Does not own

This file does not own Carrying out financial activity, external communications, or altering authority or evidence.

# Invariants

Forecast refinancing never changes current obligations.

# Integration

~~~text
Owned current debts and modeled changes
   ↓
Separate model debt effect from verified liabilities
   ↓
Authorized advisory and original record evidence consumers
~~~

# Scalability

Page only scoped original sources and fixed-cut model inputs.

# Determinism

Pin original Book, Money roles, source revision and policy basis.

# Resource safety

Unknowns remain explicit; no movement or irreversible effect from evidence reads.

# Errors

ScopeMismatch, EvidenceIncomplete, OutcomeUnknown.

# Serialization

Carry typed source references and distinct observed and hypothetical statuses.

# Testing

**Proposed; NotRun.** USD100 verified, USD40 already committed and USD50 forecast income yields USD60 verified uncommitted, not USD110.
