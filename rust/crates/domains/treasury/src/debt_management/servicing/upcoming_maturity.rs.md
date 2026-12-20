<!-- Preserve actual scope and date windows; planned design only, no implementation claimed. -->

# Ownership

This file owns Advisory maturities with original dates.

# Does not own

This file does not own Carrying out financial activity, external communications, or altering authority or evidence.

# Invariants

Later period's edited terms do not overwrite prior cut.

# Integration

~~~text
Original maturity terms and requested future window
   ↓
Preserve actual scope and date windows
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

**Proposed; NotRun.** Fiscal-year F2 input must not overwrite the F1 original for the same sovereign entity. Two USD 100 balances linked to the wrong periods cannot reconcile.
