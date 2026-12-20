<!-- Maintenance migration reconciliation evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns reconciliation references for the migration administrative record view.

# Does not own

This file does not own physical instructions, equipment control, new external actions, funds or Ledger effects.

# Invariants

Equal component counts with swapped IDs block qualification and do not authorize return to service. The reconciliation participant or observation has its own scoped identity and cannot be inferred from aggregate parity.

# Integration

~~~text
Scoped maintenance approved, historical or observed reconciliation evidence
   ↓
Maintenance migration reconciliation evidence
   ↓
Authorized migration record reader and independent reviewer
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

**Proposed; NotRun.** Synthetic: Equal component counts with swapped IDs block qualification and do not authorize return to service. Verify reconciliation preserves its individual original reference when same-looking evidence is presented from another scope. No external or physical effects.
