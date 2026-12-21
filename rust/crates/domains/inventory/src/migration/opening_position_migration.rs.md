<!-- Inventory migration opening position migration evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns opening position migration references for the migration administrative record view.

# Does not own

This file does not own physical instructions, equipment control, new external actions, funds or Ledger effects.

# Invariants

Crossed lot IDs at otherwise equal warehouse totals fail migration; prior confirmed scope remains readable. The opening position migration participant or observation has its own scoped identity and cannot be inferred from aggregate parity.

# Integration

~~~text
Scoped inventory approved, historical or observed opening position migration evidence
   ↓
Inventory migration opening position migration evidence
   ↓
Authorized migration record reader and independent reviewer
~~~

# Scalability

Index opening position migration by owner domain, Book and stable item; bound review pages and unresolved retries.

# Determinism

Reconstruct opening position migration evidence using original scope, exact values, rule revision and known-at cutoff.

# Resource safety

Present unknown and incomplete distinctly without changing original historical evidence or disclosing other scopes.

# Errors

UnqualifiedOpeningPositionMigrationEvidence, ScopeMismatch.

# Serialization

Version opening position migration identity, owner receipt, observed status and effective cut separately.

# Testing

**Proposed; NotRun.** Synthetic: Crossed lot IDs at otherwise equal warehouse totals fail migration; prior confirmed scope remains readable. Verify opening position migration preserves its individual original reference when same-looking evidence is presented from another scope. No external or physical effects.
