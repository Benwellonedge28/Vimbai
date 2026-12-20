<!-- Inventory stock stock position evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns stock position references for the stock administrative record view.

# Does not own

This file does not own physical instructions, equipment control, new external actions, funds or Ledger effects.

# Invariants

Owner qualifier from the prior companion: Scope item, location, legal owner, custody, serial/lot and condition independently; aggregate only qualified dimensions and version. Ten owned and three consigned stock remain separate; competing six-unit requests cannot both qualify. The stock position participant or observation has its own scoped identity and cannot be inferred from aggregate parity.

# Integration

~~~text
Scoped inventory approved, historical or observed stock position evidence
   ↓
Inventory stock stock position evidence
   ↓
Authorized stock record reader and independent reviewer
~~~

# Scalability

Index stock position by owner domain, Book and stable item; bound review pages and unresolved retries.

# Determinism

Reconstruct stock position evidence using original scope, exact values, rule revision and known-at cutoff.

# Resource safety

Present unknown and incomplete distinctly without changing original historical evidence or disclosing other scopes.

# Errors

UnqualifiedStockPositionEvidence, ScopeMismatch.

# Serialization

Version stock position identity, owner receipt, observed status and effective cut separately.

# Testing

**Proposed; NotRun.** Synthetic: Ten owned and three consigned stock remain separate; competing six-unit requests cannot both qualify. Verify stock position preserves its individual original reference when same-looking evidence is presented from another scope. No external or physical effects.
