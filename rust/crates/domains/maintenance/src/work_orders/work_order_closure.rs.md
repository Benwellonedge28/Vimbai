<!-- Keep closure and release status distinct; planned design only, no implementation claimed. -->

# Ownership

This file owns Keep closure and release status distinct.

# Does not own

This file does not own Physical work or operation, equipment actuation, authorization issuance, payment execution, or Ledger posting.

# Invariants

Workflow closed can coexist with failed inspection and no operational release

# Integration

~~~text
Qualified closure evidence and inspection record
   ↓
Keep closure and release status distinct
   ↓
Work report
~~~

# Scalability

Index or page scoped work order closure data at pinned source cuts with bounded working memory

# Determinism

Verify editions before work order closure qualification and preserve original identity on identical replay

# Resource safety

Check scope before loading work order closure metadata, enforce configured budgets and require Safe Rust

# Errors

Missing, stale or incompatible work order closure proof remains unresolved, not an operational outcome

# Serialization

Typed original scope, evidence revision, effective/observed cut and explicit work order closure evidence state

# Testing

**Proposed; NotRun.** Closure plus failed inspection never posts or releases
