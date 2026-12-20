<!-- Qualify vesting rule in pensions vesting; planned design only, no implementation claimed. -->

# Ownership

This file owns vesting rule administrative evidence status, stable source links and retained decisions in pensions vesting.

# Does not own

This file does not own grant issuance, real personnel or financial decisions, external actions, source-owner mutation, payments, Accounting recognition or Ledger posting.

# Invariants

Administrative evidence/readback only. Store immutable scheme-specific rule and applicability window. Do not apply new version retrospectively without explicit authority. Keep evidence lineage and effects distinct.

# Integration

~~~text
Qualified scoped vesting source references
   ↓
Qualify vesting rule in pensions vesting
   ↓
Authorized pensions vesting reviewer
~~~

# Scalability

Page by the stable vesting rule identity and owner cut; retain explicit incomplete status within resource budgets.

# Determinism

Freeze effective and recorded times, scope and evidence revisions; replays use original operation identity.

# Resource safety

Use safe Rust contracts, purpose-limited references and current viewer scope. Do not disclose protected metadata or move money.

# Errors

MissingEvidence, ScopeMismatch or OutcomeUnknown leaves prior vesting rule readback state unchanged. Never infer a pass.

# Serialization

For persisted or transmitted evidence, bind record kind and format version, tenant and Book, immutable operation ID, applicable policy or pension scheme revision, and owner evidence reference. Store secrets by protected reference only. For transient state, use no separate wire or storage format.

# Testing

**Proposed; NotRun.** Original per-file IPX12: Defined-benefit member has earned a contractual pension while no individual units are owned. Expected: Expose earned entitlement, payable state and actuarial liability separately; do not present balance as individually withdrawable cash. At Rev176 P04, verify the exact vesting rule evidence and independent status. USD1,000 opening assets with zero actual and USD25 expected return, no other flows, remain USD1,000 on the qualified actual basis; missing actual does not establish zero.
