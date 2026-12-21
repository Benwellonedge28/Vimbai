# Ownership

This file owns the Sync Server design-only interface for opaque original request dispatch-attempt and reported owner-outcome correlation; no call sequence. Exact pinned master `rust/apps/sync-server/SYNC-SERVER-DESIGN.md` line 1306 lists planned source `rust/apps/sync-server/src/application_binding/request_dispatch.rs`. Application retains authoritative source/result semantics. Sync Server records request context, transport observation and independently qualified receipt associations, not authority or domain mutation.

# Does not own

No authentication or credential procedures, Security decisions, permissions, cryptographic processing, transport routing/configuration, personal data, domain application effects, ledger posting, network/session execution or replication implementation. Existing owner contracts retain authority. This companion specifies abstract typed references only.

# Invariants

- Gateway acknowledges request but application outcome absent. Required documentary outcome: Original outcome Unknown, no dispatch success claim.
- Context includes original operation identity, source/Book/organization and replica scope references, descriptor/protocol edition, relevant owner result and receipt identity, and explicit unknown/disputed state. Request, accepted transport, synchronized observation, applied owner effect and committed result are separate.
- Independent authentication, entitlement, tenancy and protective evidence remain separately scoped to exact request context/version. Repeated original identity does not establish a second result. Interrupted handoff with unavailable receipt preserves Unknown under original identity, not speculative success, abort, rollback or retry.

# Integration

```text
scoped Sync Server request and independent owner evidence references
    ↓
application_binding/request_dispatch
    ↓
Application documentary result/receipt consumer
```

Use approved owner-supplied evidence descriptors subject to existing interfaces; no active network calls, validation mechanisms, credential values or execution procedure are described.

# Scalability

No semantic limit is imposed on legitimate scoped request/result reference sets for opaque original request dispatch-attempt and reported owner-outcome correlation; no call sequence. Apply existing configurable budgets to bounded record coverage, preserve incomplete status and original operation lineage.

# Determinism

Pin original request identity, source/descriptor edition, Book/tenant and replica scope, reported owner outcome and independent receipt identity. Equivalent records produce equivalent documentary state; incidental transport ordering or newer revisions cannot rewrite historical evidence.

# Resource safety

Use safe Rust and bounded synthetic opaque fixtures, approved Common exact values where applicable, no actual service access, authentication, private claims, protected material or external operations. Record only necessary reference metadata, no sensitive payload diagnostics.

# Errors

Missing dependency, unsupported edition, scope mismatch, conflicting original identity, explicit owner rejection and unavailable result are separate. No local ACK, queue or observation may qualify a remote accepted effect, permission or financial result.

# Serialization

Preserve typed source and original operation IDs, tenant/Book and replica scope, context/descriptor edition, reported owner result kind, opaque receipt/evidence refs, exact units/precision where applicable and explicit Unknown/NotRun. Reuse approved owner wire contracts; no active codec, protocol, key or configuration values.

# Testing

Proposed EXT145-SYNC-1306 (NotRun). Synthetic fixture: Gateway acknowledges request but application outcome absent. Expected: Original outcome Unknown, no dispatch success claim. Check exact original operation and independently reported owner result reference, source revision and scope, without live synchronization, credential verification, protected action or runtime qualification.
