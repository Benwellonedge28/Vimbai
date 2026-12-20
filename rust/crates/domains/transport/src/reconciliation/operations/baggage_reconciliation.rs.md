<!-- Transport reconciliation baggage reconciliation evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns baggage reconciliation references for the reconciliation administrative record view.

# Does not own

This file does not own physical instructions, equipment control, new external actions, funds or Ledger effects.

# Invariants

USD20 expected, USD12 observed and USD8 remitted stay distinct; USD4 gap and no proven posting. The baggage reconciliation participant or observation has its own scoped identity and cannot be inferred from aggregate parity.

# Integration

~~~text
Scoped transport approved, historical or observed baggage reconciliation evidence
   ↓
Transport reconciliation baggage reconciliation evidence
   ↓
Authorized reconciliation record reader and independent reviewer
~~~

# Scalability

Index baggage reconciliation by owner domain, Book and stable item; bound review pages and unresolved retries.

# Determinism

Reconstruct baggage reconciliation evidence using original scope, exact values, rule revision and known-at cutoff.

# Resource safety

Present unknown and incomplete distinctly without changing original historical evidence or disclosing other scopes.

# Errors

UnqualifiedBaggageReconciliationEvidence, ScopeMismatch.

# Serialization

Version baggage reconciliation identity, owner receipt, observed status and effective cut separately.

# Testing

**Proposed; NotRun.** Synthetic: USD20 expected, USD12 observed and USD8 remitted stay distinct; USD4 gap and no proven posting. Verify baggage reconciliation preserves its individual original reference when same-looking evidence is presented from another scope. No external or physical effects.
