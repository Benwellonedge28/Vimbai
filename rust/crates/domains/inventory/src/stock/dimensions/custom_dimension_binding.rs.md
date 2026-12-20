<!-- Inventory stock custom dimension binding evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns custom dimension binding references for the stock administrative record view.

# Does not own

This file does not own physical instructions, equipment control, new external actions, funds or Ledger effects.

# Invariants

Ten owned and three consigned stock remain separate; competing six-unit requests cannot both qualify. The custom dimension binding participant or observation has its own scoped identity and cannot be inferred from aggregate parity.

# Integration

~~~text
Scoped inventory approved, historical or observed custom dimension binding evidence
   ↓
Inventory stock custom dimension binding evidence
   ↓
Authorized stock record reader and independent reviewer
~~~

# Scalability

Index custom dimension binding by owner domain, Book and stable item; bound review pages and unresolved retries.

# Determinism

Reconstruct custom dimension binding evidence using original scope, exact values, rule revision and known-at cutoff.

# Resource safety

Present unknown and incomplete distinctly without changing original historical evidence or disclosing other scopes.

# Errors

UnqualifiedCustomDimensionBindingEvidence, ScopeMismatch.

# Serialization

Version custom dimension binding identity, owner receipt, observed status and effective cut separately.

# Testing

**Proposed; NotRun.** Synthetic: Ten owned and three consigned stock remain separate; competing six-unit requests cannot both qualify. Verify custom dimension binding preserves its individual original reference when same-looking evidence is presented from another scope. No external or physical effects.
