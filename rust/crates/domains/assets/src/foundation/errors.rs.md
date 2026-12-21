<!-- Nonrevealing asset lookup failures; planned design only, no implementation claimed. -->

# Ownership

This file owns nonrevealing asset lookup failures for ScopeRef and typed reason.

# Does not own

This file does not own physical operations, transactions, title enactment, Accounting recognition or Ledger posting.

# Invariants

Refusal never exposes foreign serial match

# Integration

~~~text
Scoped ScopeRef and typed reason
   ↓
Nonrevealing asset lookup failures
   ↓
Authorized errors review
~~~

# Scalability

Use scoped errors indexes and bounded pages at a frozen evidence cutoff.

# Determinism

Freeze exact identifiers and qualified model or policy editions before comparisons.

# Resource safety

Verify authorized purpose and scope before accessing independent records.

# Errors

EvidenceMissing or ScopeConflict preserves previous errors status.

# Serialization

Versioned scope, ScopeRef and typed reason, evidence cutoff and distinct qualification state.

# Testing

**Proposed; NotRun.** Leased and owned identity separated without cross-Book disclosure.
