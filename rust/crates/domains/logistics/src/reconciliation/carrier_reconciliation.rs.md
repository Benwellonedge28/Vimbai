<!-- Logistics reconciliation carrier reconciliation evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns carrier reconciliation references for the reconciliation administrative record view.

# Does not own

This file does not own physical instructions, equipment control, new external actions, funds or Ledger effects.

# Invariants

Ten dispatched, eight custody-received and seven accepted stay separate; one received stays held. The carrier reconciliation participant or observation has its own scoped identity and cannot be inferred from aggregate parity.

# Integration

~~~text
Scoped logistics approved, historical or observed carrier reconciliation evidence
   ↓
Logistics reconciliation carrier reconciliation evidence
   ↓
Authorized reconciliation record reader and independent reviewer
~~~

# Scalability

Index carrier reconciliation by owner domain, Book and stable item; bound review pages and unresolved retries.

# Determinism

Reconstruct carrier reconciliation evidence using original scope, exact values, rule revision and known-at cutoff.

# Resource safety

Present unknown and incomplete distinctly without changing original historical evidence or disclosing other scopes.

# Errors

UnqualifiedCarrierReconciliationEvidence, ScopeMismatch.

# Serialization

Version carrier reconciliation identity, owner receipt, observed status and effective cut separately.

# Testing

**Proposed; NotRun.** Synthetic: Ten dispatched, eight custody-received and seven accepted stay separate; one received stays held. Verify carrier reconciliation preserves its individual original reference when same-looking evidence is presented from another scope. No external or physical effects.
