<!-- Transport contracts operation receipt evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns operation receipt references for the contracts administrative record view.

# Does not own

This file does not own physical instructions, equipment control, new external actions, funds or Ledger effects.

# Invariants

A committed reservation, event publication and application receipt are independent; ACK is not revenue or consumer effect. The operation receipt participant or observation has its own scoped identity and cannot be inferred from aggregate parity.

# Integration

~~~text
Scoped transport approved, historical or observed operation receipt evidence
   ↓
Transport contracts operation receipt evidence
   ↓
Authorized contracts record reader and independent reviewer
~~~

# Scalability

Index operation receipt by owner domain, Book and stable item; bound review pages and unresolved retries.

# Determinism

Reconstruct operation receipt evidence using original scope, exact values, rule revision and known-at cutoff.

# Resource safety

Present unknown and incomplete distinctly without changing original historical evidence or disclosing other scopes.

# Errors

UnqualifiedOperationReceiptEvidence, ScopeMismatch.

# Serialization

Version operation receipt identity, owner receipt, observed status and effective cut separately.

# Testing

**Proposed; NotRun.** Synthetic: A committed reservation, event publication and application receipt are independent; ACK is not revenue or consumer effect. Verify operation receipt preserves its individual original reference when same-looking evidence is presented from another scope. No external or physical effects.
