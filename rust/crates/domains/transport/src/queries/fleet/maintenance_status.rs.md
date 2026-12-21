<!-- Transport queries maintenance status evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns maintenance status references for the queries administrative record view.

# Does not own

This file does not own physical instructions, equipment control, new external actions, funds or Ledger effects.

# Invariants

Bound scoped query to original cursor and watermark; later events remain excluded and revocation denies resumption. The maintenance status participant or observation has its own scoped identity and cannot be inferred from aggregate parity.

# Integration

~~~text
Scoped transport approved, historical or observed maintenance status evidence
   ↓
Transport queries maintenance status evidence
   ↓
Authorized queries record reader and independent reviewer
~~~

# Scalability

Index maintenance status by owner domain, Book and stable item; bound review pages and unresolved retries.

# Determinism

Reconstruct maintenance status evidence using original scope, exact values, rule revision and known-at cutoff.

# Resource safety

Present unknown and incomplete distinctly without changing original historical evidence or disclosing other scopes.

# Errors

UnqualifiedMaintenanceStatusEvidence, ScopeMismatch.

# Serialization

Version maintenance status identity, owner receipt, observed status and effective cut separately.

# Testing

**Proposed; NotRun.** Synthetic: Bound scoped query to original cursor and watermark; later events remain excluded and revocation denies resumption. Verify maintenance status preserves its individual original reference when same-looking evidence is presented from another scope. No external or physical effects.
