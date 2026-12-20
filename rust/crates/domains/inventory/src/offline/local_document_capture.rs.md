<!-- Inventory offline local document capture evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns local document capture references for the offline administrative record view.

# Does not own

This file does not own physical instructions, equipment control, new external actions, funds or Ledger effects.

# Invariants

Lost reply resolves exact scoped movement identity once, while changed bytes conflict. The local document capture participant or observation has its own scoped identity and cannot be inferred from aggregate parity.

# Integration

~~~text
Scoped inventory approved, historical or observed local document capture evidence
   ↓
Inventory offline local document capture evidence
   ↓
Authorized offline record reader and independent reviewer
~~~

# Scalability

Index local document capture by owner domain, Book and stable item; bound review pages and unresolved retries.

# Determinism

Reconstruct local document capture evidence using original scope, exact values, rule revision and known-at cutoff.

# Resource safety

Present unknown and incomplete distinctly without changing original historical evidence or disclosing other scopes.

# Errors

UnqualifiedLocalDocumentCaptureEvidence, ScopeMismatch.

# Serialization

Version local document capture identity, owner receipt, observed status and effective cut separately.

# Testing

**Proposed; NotRun.** Synthetic: Lost reply resolves exact scoped movement identity once, while changed bytes conflict. Verify local document capture preserves its individual original reference when same-looking evidence is presented from another scope. No external or physical effects.
