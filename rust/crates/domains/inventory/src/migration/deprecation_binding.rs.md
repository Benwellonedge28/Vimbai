<!-- Inventory migration deprecation binding evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns deprecation binding references for the migration administrative record view.

# Does not own

This file does not own physical instructions, equipment control, new external actions, funds or Ledger effects.

# Invariants

Crossed lot IDs at otherwise equal warehouse totals fail migration; prior confirmed scope remains readable. The deprecation binding participant or observation has its own scoped identity and cannot be inferred from aggregate parity.

# Integration

~~~text
Scoped inventory approved, historical or observed deprecation binding evidence
   ↓
Inventory migration deprecation binding evidence
   ↓
Authorized migration record reader and independent reviewer
~~~

# Scalability

Index deprecation binding by owner domain, Book and stable item; bound review pages and unresolved retries.

# Determinism

Reconstruct deprecation binding evidence using original scope, exact values, rule revision and known-at cutoff.

# Resource safety

Present unknown and incomplete distinctly without changing original historical evidence or disclosing other scopes.

# Errors

UnqualifiedDeprecationBindingEvidence, ScopeMismatch.

# Serialization

Version deprecation binding identity, owner receipt, observed status and effective cut separately.

# Testing

**Proposed; NotRun.** Synthetic: Crossed lot IDs at otherwise equal warehouse totals fail migration; prior confirmed scope remains readable. Verify deprecation binding preserves its individual original reference when same-looking evidence is presented from another scope. No external or physical effects.
