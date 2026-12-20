<!-- Inventory migration legacy service binding evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns legacy service binding references for the migration administrative record view.

# Does not own

This file does not own physical instructions, equipment control, new external actions, funds or Ledger effects.

# Invariants

Crossed lot IDs at otherwise equal warehouse totals fail migration; prior confirmed scope remains readable. The legacy service binding participant or observation has its own scoped identity and cannot be inferred from aggregate parity.

# Integration

~~~text
Scoped inventory approved, historical or observed legacy service binding evidence
   ↓
Inventory migration legacy service binding evidence
   ↓
Authorized migration record reader and independent reviewer
~~~

# Scalability

Index legacy service binding by owner domain, Book and stable item; bound review pages and unresolved retries.

# Determinism

Reconstruct legacy service binding evidence using original scope, exact values, rule revision and known-at cutoff.

# Resource safety

Present unknown and incomplete distinctly without changing original historical evidence or disclosing other scopes.

# Errors

UnqualifiedLegacyServiceBindingEvidence, ScopeMismatch.

# Serialization

Version legacy service binding identity, owner receipt, observed status and effective cut separately.

# Testing

**Proposed; NotRun.** Synthetic: Crossed lot IDs at otherwise equal warehouse totals fail migration; prior confirmed scope remains readable. Verify legacy service binding preserves its individual original reference when same-looking evidence is presented from another scope. No external or physical effects.
