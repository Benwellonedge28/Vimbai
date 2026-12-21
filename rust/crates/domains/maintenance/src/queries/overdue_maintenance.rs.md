<!-- Maintenance queries overdue maintenance evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns overdue maintenance references for the queries administrative record view.

# Does not own

This file does not own physical instructions, equipment control, new external actions, funds or Ledger effects.

# Invariants

Equal labels in two Books stay distinct; same-id replay retrieves only original scoped evidence. The overdue maintenance participant or observation has its own scoped identity and cannot be inferred from aggregate parity.

# Integration

~~~text
Scoped maintenance approved, historical or observed overdue maintenance evidence
   ↓
Maintenance queries overdue maintenance evidence
   ↓
Authorized queries record reader and independent reviewer
~~~

# Scalability

Index overdue maintenance by owner domain, Book and stable item; bound review pages and unresolved retries.

# Determinism

Reconstruct overdue maintenance evidence using original scope, exact values, rule revision and known-at cutoff.

# Resource safety

Present unknown and incomplete distinctly without changing original historical evidence or disclosing other scopes.

# Errors

UnqualifiedOverdueMaintenanceEvidence, ScopeMismatch.

# Serialization

Version overdue maintenance identity, owner receipt, observed status and effective cut separately.

# Testing

**Proposed; NotRun.** Synthetic: Equal labels in two Books stay distinct; same-id replay retrieves only original scoped evidence. Verify overdue maintenance preserves its individual original reference when same-looking evidence is presented from another scope. No external or physical effects.
