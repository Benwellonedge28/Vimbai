<!-- Scope current liquidity and target working capital separately; planned design only, no implementation claimed. -->

# Ownership

This file owns Actual basis and target variance.

# Does not own

This file does not own Carrying out financial activity, external communications, or altering authority or evidence.

# Invariants

Forecast inventory sale not current bank cash.

# Integration

~~~text
Authoritative AR/AP/inventory cut plus modeled timing
   ↓
Scope current liquidity and target working capital separately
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
