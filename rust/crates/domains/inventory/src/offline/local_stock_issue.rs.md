<!-- Inventory offline local stock issue evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns local stock issue references for the offline administrative record view.

# Does not own

This file does not own physical instructions, equipment control, new external actions, funds or Ledger effects.

# Invariants

Lost reply resolves exact scoped movement identity once, while changed bytes conflict. The local stock issue participant or observation has its own scoped identity and cannot be inferred from aggregate parity.

# Integration

~~~text
Scoped inventory approved, historical or observed local stock issue evidence
   ↓
Inventory offline local stock issue evidence
   ↓
Authorized offline record reader and independent reviewer
~~~

# Scalability

Index local stock issue by owner domain, Book and stable item; bound review pages and unresolved retries.

# Determinism

Reconstruct local stock issue evidence using original scope, exact values, rule revision and known-at cutoff.

# Resource safety

Present unknown and incomplete distinctly without changing original historical evidence or disclosing other scopes.

# Errors

UnqualifiedLocalStockIssueEvidence, ScopeMismatch.

# Serialization

Version local stock issue identity, owner receipt, observed status and effective cut separately.

# Testing

**Proposed; NotRun.** Synthetic: Lost reply resolves exact scoped movement identity once, while changed bytes conflict. Verify local stock issue preserves its individual original reference when same-looking evidence is presented from another scope. No external or physical effects.
