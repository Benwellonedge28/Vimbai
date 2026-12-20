<!-- Validate both enterprise identifiers exactly; planned design only, no implementation claimed. -->

# Ownership

This file owns validate both enterprise identifiers exactly for CounterpartyRefs, Book bindings and agreement scope.

# Does not own

This file does not own physical operations, transactions, title enactment, Accounting recognition or Ledger posting.

# Invariants

Equal amount under different issuer does not qualify

# Integration

~~~text
Scoped CounterpartyRefs, Book bindings and agreement scope
   ↓
Validate both enterprise identifiers exactly
   ↓
Authorized intercompany review
~~~

# Scalability

Use scoped intercompany indexes and bounded pages at a frozen evidence cutoff.

# Determinism

Freeze exact identifiers and qualified model or policy editions before comparisons.

# Resource safety

Verify authorized purpose and scope before accessing independent records.

# Errors

EvidenceMissing or ScopeConflict preserves previous intercompany status.

# Serialization

Versioned scope, CounterpartyRefs, Book bindings and agreement scope, evidence cutoff and distinct qualification state.

# Testing

**Proposed; NotRun.** Changed source entity flagged at cutover.
