<!-- Inventory stock quantity validation evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns quantity validation references for the stock administrative record view.

# Does not own

This file does not own physical instructions, equipment control, new external actions, funds or Ledger effects.

# Invariants

Owner qualifier from the prior companion: Reject invalid quantities or missing exact conversion; native source amount remains unchanged in incomplete records. Ten owned and three consigned stock remain separate; competing six-unit requests cannot both qualify. The quantity validation participant or observation has its own scoped identity and cannot be inferred from aggregate parity.

# Integration

~~~text
Scoped inventory approved, historical or observed quantity validation evidence
   ↓
Inventory stock quantity validation evidence
   ↓
Authorized stock record reader and independent reviewer
~~~

# Scalability

Index quantity validation by owner domain, Book and stable item; bound review pages and unresolved retries.

# Determinism

Reconstruct quantity validation evidence using original scope, exact values, rule revision and known-at cutoff.

# Resource safety

Present unknown and incomplete distinctly without changing original historical evidence or disclosing other scopes.

# Errors

UnqualifiedQuantityValidationEvidence, ScopeMismatch.

# Serialization

Version quantity validation identity, owner receipt, observed status and effective cut separately.

# Testing

**Proposed; NotRun.** Synthetic: Ten owned and three consigned stock remain separate; competing six-unit requests cannot both qualify. Verify quantity validation preserves its individual original reference when same-looking evidence is presented from another scope. No external or physical effects.
