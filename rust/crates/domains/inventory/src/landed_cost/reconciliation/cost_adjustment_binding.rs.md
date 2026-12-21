<!-- Inventory landed cost reconciliation cost adjustment binding evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns cost adjustment binding references for the landed cost reconciliation administrative record view.

# Does not own

This file does not own physical instructions, equipment control, new external actions, funds or Ledger effects.

# Invariants

Return of two prior USD3 units retains USD6 basis without treating price change to USD4 as original cost. The cost adjustment binding participant or observation has its own scoped identity and cannot be inferred from aggregate parity.

# Integration

~~~text
Scoped inventory approved, historical or observed cost adjustment binding evidence
   ↓
Inventory landed cost reconciliation cost adjustment binding evidence
   ↓
Authorized landed cost reconciliation record reader and independent reviewer
~~~

# Scalability

Index cost adjustment binding by owner domain, Book and stable item; bound review pages and unresolved retries.

# Determinism

Reconstruct cost adjustment binding evidence using original scope, exact values, rule revision and known-at cutoff.

# Resource safety

Present unknown and incomplete distinctly without changing original historical evidence or disclosing other scopes.

# Errors

UnqualifiedCostAdjustmentBindingEvidence, ScopeMismatch.

# Serialization

Version cost adjustment binding identity, owner receipt, observed status and effective cut separately.

# Testing

**Proposed; NotRun.** Synthetic: Return of two prior USD3 units retains USD6 basis without treating price change to USD4 as original cost. Verify cost adjustment binding preserves its individual original reference when same-looking evidence is presented from another scope. No external or physical effects.
