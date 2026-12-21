<!-- Contracts policy version contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the proposed `policies::policy_version` Contracts boundary. Implement it at `src/policies/policy_version.rs` after the corresponding qualified gates are available.

# Does not own

This file does not own Access Control grants, legal judgments, procurement authority, payment settlement, Accounting recognition or Ledger Core posting. Resolve those facts through their responsible owners; no live communications, procurement execution, transfer of funds, physical controls or stock/financial effects.

# Invariants

Read decision under the effective edition and preserve past decisions under their original basis. Preserve governing authority even when local configuration is less restrictive

# Integration

~~~text
competent policy owner and governing context
   ↓
Contracts policy version contract
   ↓
Contracts action qualifier
~~~

# Scalability

No semantic limit is imposed on eligible contract work or evidence. Page scoped reads or segment work under explicit deployment budgets; preserve admitted state and return typed continuation

# Determinism

Pin effective time, rule and content editions before evaluating authority or outcomes. Order equal timestamps by authoritative sequence and stable ID; replay uses the original input identity

# Resource safety

Use safe Rust, release admission leases on cancellation, and keep restricted source bytes with their owners. Do not hold a store transaction across a network call or disclose private context through errors

# Errors

Distinguish PolicyUnavailable / ReviewRequired. If a business outcome is uncertain, retain original operation identity and use receipt recovery instead of sending a new intent

# Serialization

Use a versioned typed representation with `rule_ref, edition, applicable_scope, condition_ids`. Keep missing, withheld, explicit zero and unsupported state distinct. Unknown state-changing versions cannot mutate authoritative data

# Testing

**Proposed; NotRun.** Rev176 named scenario (NotRun): Use a valid actor but authorization for another Book or expired policy. No record metadata, approval or durable effect is exposed. A later authorized retry remains linked to its original binding. Exercise the archived policy version invariant under that exact scoped evidence; check unknown and wrong-scope proof independently and record no dependent effect
