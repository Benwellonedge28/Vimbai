# Ownership

This file owns the proposed Sync Server documentary interface for route revision metadata compatibility citation, at exact planned module `rust/apps/sync-server/src/routing/route_version.rs`. [Owner master](../../SYNC-SERVER-DESIGN.md) line 859; SHA-256 `0d2a4250fbf62b83d992094edfe148887c6567a091652facdd700a7b94d87014`. Review baseline f92f21c4bca020860b7ecc05f7cb6133a3fa2a87 with prior 136 and 138–144 design overlays.



# Does not own

It does not own live connection/session operations, actual credential or token handling, request dispatch, network communication, authorization decisions, applying synchronized mutations, storage engines or business effects. Offline Sync owns replication semantics, Security and Identity retain authoritative decisions, Wire owns shared representations, Gateway owns shared routing/admission semantics, and Runtime owns resource scheduling.

# Invariants

Proposed documentary record: `RouteVersionRef{route_ref,interface_revision,compatibility_report_ref_or_absent}`. Every owner-qualified reference retains its exact identity, scope, interface revision and reported observation state. Specific case: request descriptor refers prior interface version but no compatibility report; expected: retain unqualified version association. Neither transport acknowledgement nor a local operation label proves authoritative Sync mutation, business effect or permission.

# Integration

```text
declared Sync Server interface and synthetic owner report metadata
    ↓
routing/route_version.rs documentary contract
    ↓
independent shared-interface or owner evidence reviewer
```

# Scalability

No semantic limit is imposed on independent route revision metadata compatibility citation records or scope identities. Bounded review batches must preserve exact snapshot revisions, continuation, and incomplete owner evidence. Resource governance is distinct from protocol semantics.

# Determinism

Given the exact same fake record, cited interface versions and owner report identities, the expected result is “retain unqualified version association”. Display names, arrival order and local labels do not replace authoritative correlations or revisions.

# Resource safety

Use isolated inert examples only. Never connect listeners, create sessions, access actual credentials, dispatch requests or read/mutate real user content. Explicit partial review and unproven cleanup remain separate statuses rather than completion. Production resources and private payloads are outside this design.

# Errors

The named fixture discrepancy (request descriptor refers prior interface version but no compatibility report) remains attributable to its record. Distinguish absent, invalid, stale and conflicting evidence; unknown owner outcome is not failure or success. Report a documentary qualification blocker, not a live authorization decision.

# Serialization

Use a proposed versioned documentary envelope containing `RouteVersionRef{route_ref,interface_revision,compatibility_report_ref_or_absent}`, owner/interface revision and explicit evidence disposition. Preserve exact opaque identifier strings, missing versus empty and reported versus authoritative status. This is not a production wire schema or credential representation.

# Testing

- `SYNC145-ROUTING-ROUTE-VERSION-RS-MD` — **NotRun (proposed synthetic fixture)**: request descriptor refers prior interface version but no compatibility report; expected: retain unqualified version association.
- Synthetic descriptor round-trip preserves identities, explicit unknown/absent states and source revision. No actual listener, network or storage operation is used.

Actual implementation, policy and operational qualification remain separately held pending canonical owner contracts, governance review and independently executed acceptance.
