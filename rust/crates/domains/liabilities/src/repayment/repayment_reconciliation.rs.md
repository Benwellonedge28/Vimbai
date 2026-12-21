<!-- Resolve deferred settlement without replaying effect; planned design only, no implementation claimed. -->

# Ownership

This file owns qualification join of payment, owner application and ledger evidence.

# Does not own

This file does not own provider execution or automatic retry of financial effects.

# Invariants

Fresh authoritative scope precedes new application, but lost reply uses same original operation

# Integration

~~~text
Payment intake and Ledger evidence
   ↓
Resolve deferred settlement without replaying effect
   ↓
Liability reconciliation view
~~~

# Scalability

Process evidence updates by indexed original operation ID

# Determinism

Frozen cuts keep prior reports reproducible

# Resource safety

Policy withdrawal prevents new write; unresolved stays explicit

# Errors

StaleAuthority or OutcomeUnknown

# Serialization

OriginalOperationId, policy revision, separate receipt refs

# Testing

**Proposed; NotRun.** Rev 5 withdrawal blocks provisional draft; known committed original can be read without reapplying.
