<!-- Inventory document binding stock bin card evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns bin card references for the document binding stock administrative record view.

# Does not own

This file does not own physical instructions, equipment control, new external actions, funds or Ledger effects.

# Invariants

Ten ordered, nine dispatched, eight arrived and seven accepted must remain separate. The bin card participant or observation has its own scoped identity and cannot be inferred from aggregate parity.

# Integration

~~~text
Scoped inventory approved, historical or observed bin card evidence
   ↓
Inventory document binding stock bin card evidence
   ↓
Authorized document binding stock record reader and independent reviewer
~~~

# Scalability

Index bin card by owner domain, Book and stable item; bound review pages and unresolved retries.

# Determinism

Reconstruct bin card evidence using original scope, exact values, rule revision and known-at cutoff.

# Resource safety

Present unknown and incomplete distinctly without changing original historical evidence or disclosing other scopes.

# Errors

UnqualifiedBinCardEvidence, ScopeMismatch.

# Serialization

Version bin card identity, owner receipt, observed status and effective cut separately.

# Testing

**Proposed; NotRun.** Synthetic: Ten ordered, nine dispatched, eight arrived and seven accepted must remain separate. Verify bin card preserves its individual original reference when same-looking evidence is presented from another scope. No external or physical effects.
