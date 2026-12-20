<!-- Inventory stock balance consistency evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns balance consistency references for the stock administrative record view.

# Does not own

This file does not own physical instructions, equipment control, new external actions, funds or Ledger effects.

# Invariants

Owner qualifier from the prior companion: Require zero unexplained units across authoritative opening and complete movement cut; matching totals don't prove owner or lot attribution. Ten owned and three consigned stock remain separate; competing six-unit requests cannot both qualify. The balance consistency participant or observation has its own scoped identity and cannot be inferred from aggregate parity.

# Integration

~~~text
Scoped inventory approved, historical or observed balance consistency evidence
   ↓
Inventory stock balance consistency evidence
   ↓
Authorized stock record reader and independent reviewer
~~~

# Scalability

Index balance consistency by owner domain, Book and stable item; bound review pages and unresolved retries.

# Determinism

Reconstruct balance consistency evidence using original scope, exact values, rule revision and known-at cutoff.

# Resource safety

Present unknown and incomplete distinctly without changing original historical evidence or disclosing other scopes.

# Errors

UnqualifiedBalanceConsistencyEvidence, ScopeMismatch.

# Serialization

Version balance consistency identity, owner receipt, observed status and effective cut separately.

# Testing

**Proposed; NotRun.** Synthetic: Ten owned and three consigned stock remain separate; competing six-unit requests cannot both qualify. Verify balance consistency preserves its individual original reference when same-looking evidence is presented from another scope. No external or physical effects.
