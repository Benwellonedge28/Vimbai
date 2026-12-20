<!-- Maintenance queries inspection history evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns inspection history references for the queries administrative record view.

# Does not own

This file does not own physical instructions, equipment control, new external actions, funds or Ledger effects.

# Invariants

Equal labels in two Books stay distinct; same-id replay retrieves only original scoped evidence. The inspection history participant or observation has its own scoped identity and cannot be inferred from aggregate parity.

# Integration

~~~text
Scoped maintenance approved, historical or observed inspection history evidence
   ↓
Maintenance queries inspection history evidence
   ↓
Authorized queries record reader and independent reviewer
~~~

# Scalability

Index inspection history by owner domain, Book and stable item; bound review pages and unresolved retries.

# Determinism

Reconstruct inspection history evidence using original scope, exact values, rule revision and known-at cutoff.

# Resource safety

Present unknown and incomplete distinctly without changing original historical evidence or disclosing other scopes.

# Errors

UnqualifiedInspectionHistoryEvidence, ScopeMismatch.

# Serialization

Version inspection history identity, owner receipt, observed status and effective cut separately.

# Testing

**Proposed; NotRun.** Synthetic: Equal labels in two Books stay distinct; same-id replay retrieves only original scoped evidence. Verify inspection history preserves its individual original reference when same-looking evidence is presented from another scope. No external or physical effects.
