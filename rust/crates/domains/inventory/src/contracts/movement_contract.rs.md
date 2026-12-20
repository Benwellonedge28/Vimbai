<!-- Inventory contracts movement contract evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns movement contract references for the contracts administrative record view.

# Does not own

This file does not own physical instructions, equipment control, new external actions, funds or Ledger effects.

# Invariants

Till sync and Transport delivery without Inventory acceptance leave stock and posting unverified. The movement contract participant or observation has its own scoped identity and cannot be inferred from aggregate parity.

# Integration

~~~text
Scoped inventory approved, historical or observed movement contract evidence
   ↓
Inventory contracts movement contract evidence
   ↓
Authorized contracts record reader and independent reviewer
~~~

# Scalability

Index movement contract by owner domain, Book and stable item; bound review pages and unresolved retries.

# Determinism

Reconstruct movement contract evidence using original scope, exact values, rule revision and known-at cutoff.

# Resource safety

Present unknown and incomplete distinctly without changing original historical evidence or disclosing other scopes.

# Errors

UnqualifiedMovementContractEvidence, ScopeMismatch.

# Serialization

Version movement contract identity, owner receipt, observed status and effective cut separately.

# Testing

**Proposed; NotRun.** Synthetic: Till sync and Transport delivery without Inventory acceptance leave stock and posting unverified. Verify movement contract preserves its individual original reference when same-looking evidence is presented from another scope. No external or physical effects.
