<!-- Qualify grandfathering in pensions entitlements / protection; planned design only, no implementation claimed. -->

# Ownership

This file owns grandfathering administrative evidence status, stable source links and retained decisions in pensions entitlements / protection.

# Does not own

This file does not own grant issuance, real personnel or financial decisions, external actions, source-owner mutation, payments, Accounting recognition or Ledger posting.

# Invariants

Administrative evidence/readback only. Apply transitional rules to eligible cohort without deleting old choices or prior entitlement history. Keep evidence lineage and effects distinct.

# Integration

~~~text
Qualified scoped entitlements / protection source references
   ↓
Qualify grandfathering in pensions entitlements / protection
   ↓
Authorized pensions entitlements / protection reviewer
~~~

# Scalability

Page by the stable grandfathering identity and owner cut; retain explicit incomplete status within resource budgets.

# Determinism

Freeze effective and recorded times, scope and evidence revisions; replays use original operation identity.

# Resource safety

Use safe Rust contracts, purpose-limited references and current viewer scope. Do not disclose protected metadata or move money.

# Errors

MissingEvidence, ScopeMismatch or OutcomeUnknown leaves prior grandfathering readback state unchanged. Never infer a pass.

# Serialization

For persisted or transmitted evidence, bind record kind and format version, tenant and Book, immutable operation ID, applicable policy or pension scheme revision, and owner evidence reference. Store secrets by protected reference only. For transient state, use no separate wire or storage format.

# Testing

**Proposed; NotRun.** Original per-file IPX12: Defined-benefit member has earned a contractual pension while no individual units are owned. Expected: Expose earned entitlement, payable state and actuarial liability separately; do not present balance as individually withdrawable cash. At Rev176 P06, verify the exact grandfathering evidence and independent status. USD60 approved and USD40 observed leaves USD20 open; posting a journal cannot mark the remainder settled.
