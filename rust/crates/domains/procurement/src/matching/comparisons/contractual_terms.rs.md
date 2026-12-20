<!-- Compare frozen terms against independently received invoice proof; planned design only, no implementation claimed. -->

# Ownership

This file owns Compare frozen terms against independently received invoice proof.

# Does not own

This file does not own Supplier messaging, award issue, material movements, payment execution or Ledger effects.

# Invariants

Check exact fenced revision and current authority; unknown outcomes resolve using original identity only. New price basis demands fresh exact authorization.

# Integration

~~~text
Qualified scoped contractual terms source and exact declared references
   ↓
Compare frozen terms against independently received invoice proof
   ↓
procurement matching review and audit
~~~

# Scalability

Index scoped contractual terms records by version and enforce bounded work within pinned cuts

# Determinism

Use fixed owner evidence editions and exact values when correlating contractual terms

# Resource safety

Verify live grant before contractual terms refs are retrieved and preserve Safe Rust

# Errors

Unknown or mismatched contractual terms keeps an explicit unresolved state

# Serialization

Typed scoped original ID, source revision and contractual terms result distinct from qualified owner effects

# Testing

**Proposed; NotRun.** New price basis demands fresh exact authorization
