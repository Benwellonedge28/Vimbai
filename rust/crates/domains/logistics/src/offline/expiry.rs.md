<!-- Logistics offline expiry evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns expiry references for the offline administrative record view.

# Does not own

This file does not own physical instructions, equipment control, new external actions, funds or Ledger effects.

# Invariants

Acknowledge only original accepted seven-carton receipt after interruption and preserve scope. The expiry participant or observation has its own scoped identity and cannot be inferred from aggregate parity.

# Integration

~~~text
Scoped logistics approved, historical or observed expiry evidence
   ↓
Logistics offline expiry evidence
   ↓
Authorized offline record reader and independent reviewer
~~~

# Scalability

Index expiry by owner domain, Book and stable item; bound review pages and unresolved retries.

# Determinism

Reconstruct expiry evidence using original scope, exact values, rule revision and known-at cutoff.

# Resource safety

Present unknown and incomplete distinctly without changing original historical evidence or disclosing other scopes.

# Errors

UnqualifiedExpiryEvidence, ScopeMismatch.

# Serialization

Version expiry identity, owner receipt, observed status and effective cut separately.

# Testing

**Proposed; NotRun.** Synthetic: Acknowledge only original accepted seven-carton receipt after interruption and preserve scope. Verify expiry preserves its individual original reference when same-looking evidence is presented from another scope. No external or physical effects.
