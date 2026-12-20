<!-- Bind supplier and accepted service to same obligation; planned design only, no implementation claimed. -->

# Ownership

This file owns bind supplier and accepted service to same obligation for SupplierId, service evidence and invoice link.

# Does not own

This file does not own physical operations, transactions, title enactment, Accounting recognition or Ledger posting.

# Invariants

Wrong supplier cannot be matched by amount alone

# Integration

~~~text
Scoped SupplierId, service evidence and invoice link
   ↓
Bind supplier and accepted service to same obligation
   ↓
Authorized supplier obligation review
~~~

# Scalability

Use scoped supplier obligation indexes and bounded pages at a frozen evidence cutoff.

# Determinism

Freeze exact identifiers and qualified model or policy editions before comparisons.

# Resource safety

Verify authorized purpose and scope before accessing independent records.

# Errors

EvidenceMissing or ScopeConflict preserves previous supplier obligation status.

# Serialization

Versioned scope, SupplierId, service evidence and invoice link, evidence cutoff and distinct qualification state.

# Testing

**Proposed; NotRun.** Invoice80 ties only to accepted same-supplier100.
