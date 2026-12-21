<!-- Distinguish confirmation from assessment; planned design only, no implementation claimed. -->

# Ownership

This file owns Confirmed match/settlement evidence only.

# Does not own

This file does not own External transfer, funding, communications, owner posting or changing source scope.

# Invariants

No journal qualification without separate owner.

# Integration

~~~text
Independent accepted application and immutable invoice scope
   ↓
Distinguish confirmation from assessment
   ↓
Authorized document and accounting evidence views
~~~

# Scalability

Page scoped history and receipts pinned to exact requested cut.

# Determinism

Retain original ID, currency, effective status and source version.

# Resource safety

No stale data or missing proof can qualify protected effect.

# Errors

ScopeMismatch, EvidenceIncomplete, OutcomeUnknown.

# Serialization

Version exact underlying scoped references and evidence classes.

# Testing

**Proposed; NotRun.** USD 100 issued and USD 30 observed: restore original decision after reply loss. Without independently qualified application still USD 100 due; after application USD 70, journal not posted until owner receipt.
