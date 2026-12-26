# Ownership

This file owns the proposed Sync Server documentary interface for admission local facade composing the declared child evidence interfaces, at exact planned module `rust/apps/sync-server/src/admission/mod.rs`. [Owner master](../../SYNC-SERVER-DESIGN.md) line 998; SHA-256 `0d2a4250fbf62b83d992094edfe148887c6567a091652facdd700a7b94d87014`. Review baseline f92f21c4bca020860b7ecc05f7cb6133a3fa2a87 with prior 136 and 138–144 design overlays.

Exact direct-child source-local design closure. All named child companions are present, and their independent roles are preserved:

- [admission_binding.rs.md](admission_binding.rs.md)
- [admission_context.rs.md](admission_context.rs.md)
- [connection_admission.rs.md](connection_admission.rs.md)
- [device_admission.rs.md](device_admission.rs.md)
- [pressure_binding.rs.md](pressure_binding.rs.md)
- [rate_policy_binding.rs.md](rate_policy_binding.rs.md)
- [refusal.rs.md](refusal.rs.md)
- [request_admission.rs.md](request_admission.rs.md)
- [tenant_admission.rs.md](tenant_admission.rs.md)
- [workload_admission.rs.md](workload_admission.rs.md)

# Does not own

It does not own live connection/session operations, actual credential or token handling, request dispatch, network communication, authorization decisions, applying synchronized mutations, storage engines or business effects. Offline Sync owns replication semantics, Security and Identity retain authoritative decisions, Wire owns shared representations, Gateway owns shared routing/admission semantics, and Runtime owns resource scheduling.

# Invariants

Proposed documentary record: `admissionCatalogue{interface_revision,child_contract_refs,owner_report_refs,unresolved_refs,completion_tag}`. Every owner-qualified reference retains its exact identity, scope, interface revision and reported observation state. Specific case: one required admission child evidence report is absent; expected: retain incomplete admission evidence qualification rather than absorb child responsibility. Neither transport acknowledgement nor a local operation label proves authoritative Sync mutation, business effect or permission.

# Integration

```text
declared Sync Server interface and synthetic owner report metadata
    ↓
admission/mod.rs documentary contract
    ↓
independent shared-interface or owner evidence reviewer
```

# Scalability

No semantic limit is imposed on independent admission local facade composing the declared child evidence interfaces records or scope identities. Bounded review batches must preserve exact snapshot revisions, continuation, and incomplete owner evidence. Resource governance is distinct from protocol semantics.

# Determinism

Given the exact same fake record, cited interface versions and owner report identities, the expected result is “retain incomplete admission evidence qualification rather than absorb child responsibility”. Display names, arrival order and local labels do not replace authoritative correlations or revisions.

# Resource safety

Use isolated inert examples only. Never connect listeners, create sessions, access actual credentials, dispatch requests or read/mutate real user content. Explicit partial review and unproven cleanup remain separate statuses rather than completion. Production resources and private payloads are outside this design.

# Errors

The named fixture discrepancy (one required admission child evidence report is absent) remains attributable to its record. Distinguish absent, invalid, stale and conflicting evidence; unknown owner outcome is not failure or success. Report a documentary qualification blocker, not a live authorization decision.

# Serialization

Use a proposed versioned documentary envelope containing `admissionCatalogue{interface_revision,child_contract_refs,owner_report_refs,unresolved_refs,completion_tag}`, owner/interface revision and explicit evidence disposition. Preserve exact opaque identifier strings, missing versus empty and reported versus authoritative status. This is not a production wire schema or credential representation.

# Testing

- `SYNC145-ADMISSION-MOD-RS-MD` — **NotRun (proposed synthetic fixture)**: one required admission child evidence report is absent; expected: retain incomplete admission evidence qualification rather than absorb child responsibility.
- Synthetic descriptor round-trip preserves identities, explicit unknown/absent states and source revision. No actual listener, network or storage operation is used.

Actual implementation, policy and operational qualification remain separately held pending canonical owner contracts, governance review and independently executed acceptance.
