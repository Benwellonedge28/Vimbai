<!-- Logistics persistence consignments evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns consignments references for the persistence administrative record view.

# Does not own

This file does not own physical instructions, equipment control, new external actions, funds or Ledger effects.

# Invariants

Exact custody receipt lookup returns original scope without creating a duplicate acceptance. The consignments participant or observation has its own scoped identity and cannot be inferred from aggregate parity.

# Integration

~~~text
Scoped logistics approved, historical or observed consignments evidence
   ↓
Logistics persistence consignments evidence
   ↓
Authorized persistence record reader and independent reviewer
~~~

# Scalability

Index consignments by owner domain, Book and stable item; bound review pages and unresolved retries.

# Determinism

Reconstruct consignments evidence using original scope, exact values, rule revision and known-at cutoff.

# Resource safety

Present unknown and incomplete distinctly without changing original historical evidence or disclosing other scopes.

# Errors

UnqualifiedConsignmentsEvidence, ScopeMismatch.

# Serialization

Version consignments identity, owner receipt, observed status and effective cut separately.

# Testing

**Proposed; NotRun.** Synthetic: Exact custody receipt lookup returns original scope without creating a duplicate acceptance. Verify consignments preserves its individual original reference when same-looking evidence is presented from another scope. No external or physical effects.
