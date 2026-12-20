<!-- Transport queries query scope evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns query scope references for the queries administrative record view.

# Does not own

This file does not own physical instructions, equipment control, new external actions, funds or Ledger effects.

# Invariants

Bound scoped query to original cursor and watermark; later events remain excluded and revocation denies resumption. The query scope participant or observation has its own scoped identity and cannot be inferred from aggregate parity.

# Integration

~~~text
Scoped transport approved, historical or observed query scope evidence
   ↓
Transport queries query scope evidence
   ↓
Authorized queries record reader and independent reviewer
~~~

# Scalability

Index query scope by owner domain, Book and stable item; bound review pages and unresolved retries.

# Determinism

Reconstruct query scope evidence using original scope, exact values, rule revision and known-at cutoff.

# Resource safety

Present unknown and incomplete distinctly without changing original historical evidence or disclosing other scopes.

# Errors

UnqualifiedQueryScopeEvidence, ScopeMismatch.

# Serialization

Version query scope identity, owner receipt, observed status and effective cut separately.

# Testing

**Proposed; NotRun.** Synthetic: Bound scoped query to original cursor and watermark; later events remain excluded and revocation denies resumption. Verify query scope preserves its individual original reference when same-looking evidence is presented from another scope. No external or physical effects.
