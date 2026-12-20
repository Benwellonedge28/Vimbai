<!-- Maintenance persistence operation state evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns operation state references for the persistence administrative record view.

# Does not own

This file does not own physical instructions, equipment control, new external actions, funds or Ledger effects.

# Invariants

Stable object scope prevents foreign reads even when display label matches. The operation state participant or observation has its own scoped identity and cannot be inferred from aggregate parity.

# Integration

~~~text
Scoped maintenance approved, historical or observed operation state evidence
   ↓
Maintenance persistence operation state evidence
   ↓
Authorized persistence record reader and independent reviewer
~~~

# Scalability

Index operation state by owner domain, Book and stable item; bound review pages and unresolved retries.

# Determinism

Reconstruct operation state evidence using original scope, exact values, rule revision and known-at cutoff.

# Resource safety

Present unknown and incomplete distinctly without changing original historical evidence or disclosing other scopes.

# Errors

UnqualifiedOperationStateEvidence, ScopeMismatch.

# Serialization

Version operation state identity, owner receipt, observed status and effective cut separately.

# Testing

**Proposed; NotRun.** Synthetic: Stable object scope prevents foreign reads even when display label matches. Verify operation state preserves its individual original reference when same-looking evidence is presented from another scope. No external or physical effects.
