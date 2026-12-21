<!-- Inventory stock expired evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns expired references for the stock administrative record view.

# Does not own

This file does not own physical instructions, equipment control, new external actions, funds or Ledger effects.

# Invariants

Owner qualifier from the prior companion: Verify expiry policy/calendar and current condition; unavailable expiry evidence does not produce optimistic saleability. Ten owned and three consigned stock remain separate; competing six-unit requests cannot both qualify. The expired participant or observation has its own scoped identity and cannot be inferred from aggregate parity.

# Integration

~~~text
Scoped inventory approved, historical or observed expired evidence
   ↓
Inventory stock expired evidence
   ↓
Authorized stock record reader and independent reviewer
~~~

# Scalability

Index expired by owner domain, Book and stable item; bound review pages and unresolved retries.

# Determinism

Reconstruct expired evidence using original scope, exact values, rule revision and known-at cutoff.

# Resource safety

Present unknown and incomplete distinctly without changing original historical evidence or disclosing other scopes.

# Errors

UnqualifiedExpiredEvidence, ScopeMismatch.

# Serialization

Version expired identity, owner receipt, observed status and effective cut separately.

# Testing

**Proposed; NotRun.** Synthetic: Ten owned and three consigned stock remain separate; competing six-unit requests cannot both qualify. Verify expired preserves its individual original reference when same-looking evidence is presented from another scope. No external or physical effects.
