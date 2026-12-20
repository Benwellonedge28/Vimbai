<!-- Compare exact contract evidence and applied invoice links; planned design only, no implementation claimed. -->

# Ownership

This file owns compare exact contract evidence and applied invoice links for ContractCut, obligation refs and partial billed components.

# Does not own

This file does not own physical operations, transactions, title enactment, Accounting recognition or Ledger posting.

# Invariants

No double count of service and same-basis invoice

# Integration

~~~text
Scoped ContractCut, obligation refs and partial billed components
   ↓
Compare exact contract evidence and applied invoice links
   ↓
Authorized reconciliation review
~~~

# Scalability

Use scoped reconciliation indexes and bounded pages at a frozen evidence cutoff.

# Determinism

Freeze exact identifiers and qualified model or policy editions before comparisons.

# Resource safety

Verify authorized purpose and scope before accessing independent records.

# Errors

EvidenceMissing or ScopeConflict preserves previous reconciliation status.

# Serialization

Versioned scope, ContractCut, obligation refs and partial billed components, evidence cutoff and distinct qualification state.

# Testing

**Proposed; NotRun.** 100 total remains despite linked invoice80.
