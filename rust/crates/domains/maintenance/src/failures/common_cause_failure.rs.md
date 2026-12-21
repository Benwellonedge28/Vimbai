# Ownership

This file owns the planned Maintenance record and eligibility contract for `failures::common_cause_failure`, implemented at `src/failures/common_cause_failure.rs` only after applicable gates are qualified.

Exact repository placement verified against [pinned master](../../MAINTENANCE-DESIGN.md) line 927 for `rust/crates/domains/maintenance/src/failures/common_cause_failure.rs`. Planned design only, not implementation evidence.

# Does not own

This file does not own physical operating instructions, equipment control, safety authority, inventory custody, settlement or ledger posting. External effects require independently verified owner outcomes.

# Invariants

Retain suspected and verified common-cause results independently. Observation, competence, qualified determination and operative decision are independent.

Reconciliation rule: Common-cause annotation on reviewed office-service reports identifies the exact independent review edition without asserting any causal mechanism.

# Integration

```text
verified records, observations and competent reviewers
   ↓
failures::common_cause_failure
   ↓
Maintenance condition and independent evidence review
```

Bind scope and governing edition first; preserve source authority and prior durable facts.

# Scalability

No semantic limit is imposed on eligible scoped records. Process bounded work with continuation and record exact verified coverage; no partial batch is silently qualified.

# Determinism

Use qualified effective clock, immutable scope and original operation identity. Sequence observations and decisions using authoritative order, not arrival. Identical replay cannot create a new qualifying effect.

# Resource safety

Use safe Rust, redact before logging or disclosure, and release resource leases on cancellation. Do not hold a storage transaction over independent owner calls. This boundary cannot call machine controls.

# Errors

Distinguish EvidenceMismatch / SourceUnavailable. Preserve unknown effects by original ID and reject stale or unqualified authority before changes.

# Serialization

Use versioned typed representations for `object_id, source_id, edition, status, observed_at`. Preserve missing, withheld, zero and invalid independently, plus exact units when applicable.

# Testing

File-specific proposed acceptance (NotRun): Two office printer reports have a shared note but only one is covered by review R. Expect shared-cause status unresolved for the second report.

Case trace: [e08](../../MAINTENANCE-EXECUTION-AND-RELEASE-ACCEPTANCE-121.md#e08).

See [E08](../../MAINTENANCE-EXECUTION-AND-RELEASE-ACCEPTANCE-121.md#e08). **NotRun.** Assert the invariant above against the qualified fixture and its nearby missing or wrong-edition variant; replay with original IDs and check no unowned effect occurred.
