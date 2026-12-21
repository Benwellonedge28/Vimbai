<!-- Logistics persistence reconciliation evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns reconciliation references for the persistence administrative record view.

# Does not own

This file does not own physical instructions, equipment control, new external actions, funds or Ledger effects.

# Invariants

Exact custody receipt lookup returns original scope without creating a duplicate acceptance. The reconciliation participant or observation has its own scoped identity and cannot be inferred from aggregate parity.

# Integration

~~~text
Scoped logistics approved, historical or observed reconciliation evidence
   ↓
Logistics persistence reconciliation evidence
   ↓
Authorized persistence record reader and independent reviewer
~~~

# Scalability

Index reconciliation by owner domain, Book and stable item; bound review pages and unresolved retries.

# Determinism

Reconstruct reconciliation evidence using original scope, exact values, rule revision and known-at cutoff.

# Resource safety

Present unknown and incomplete distinctly without changing original historical evidence or disclosing other scopes.

# Errors

UnqualifiedReconciliationEvidence, ScopeMismatch.

# Serialization

Version reconciliation identity, owner receipt, observed status and effective cut separately.

# Testing

**Proposed; NotRun.** Synthetic: Exact custody receipt lookup returns original scope without creating a duplicate acceptance. Verify reconciliation preserves its individual original reference when same-looking evidence is presented from another scope. No external or physical effects.
