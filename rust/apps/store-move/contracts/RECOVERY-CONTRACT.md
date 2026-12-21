# Ownership

This file owns original migration session identity and checkpoint evidence consistency. The owner master declares the exact location at [`rust/apps/store-move/STORE-MOVE-DESIGN.md`](../STORE-MOVE-DESIGN.md#L2618). The existing application's implementation-facing baseline is [`rust/apps/store-move/src/lib.rs.md`](../src/lib.rs.md); the related ownership boundary is [`rust/crates/adapters/database/DATABASE-DESIGN.md`](../../../crates/adapters/database/DATABASE-DESIGN.md). This is a documentary contract for the named recovery contract, not a runtime implementation or execution result.

# Does not own

This file does not duplicate shared owner-domain authority, authorization, real configuration changes, actual hosting or database migration, network calls, credentials, financial posting or settlement. Owner-qualified results remain separate from application observations. The existing active source tree is not migrated or modified.

# Invariants

Interrupted migration remains same session; prior verified work not automatically discarded or repeated, unknown owner outcomes explicit. Inputs retain exact original operation/session or workload identity, owner scope, declared configuration/profile and source revision. A structurally sound record or matching aggregate count does not establish a qualified owner outcome.

# Integration

```text
versioned synthetic store-move observation and opaque owner evidence
   ↓
store-move recovery contract contract
   ↓
owner-qualified result record or explicit incomplete observation
```

Preserve the source identity and declared status when handing off. No external operation, authority grant or active configuration is part of this design.

# Scalability

No semantic limit is imposed on legitimate original migration session identity and checkpoint evidence consistency records. Configure bounded work and retain exact scoped continuation references, reporting incomplete work rather than dropping records or declaring partial evidence complete.

# Determinism

Pin the source observation, owner scope, configuration/profile edition, original operation identity and independent expected evidence. Repeat equivalent fixtures against the same source cut and compare stable result status and exact record IDs. Old qualified observations remain historical; unknown current evidence remains unresolved.

# Resource safety

Future implementation must use safe Rust, bounded temporary resources and cooperative cancellation. Isolate synthetic fixtures and avoid disclosure of real credentials, sensitive payloads or unrelated records. Retain previously qualified evidence when work is interrupted. No live deployment, migration, configuration operation, external call or financial action is performed.

# Errors

Distinguish malformed descriptor, unsupported profile, missing source/owner evidence, conflicting scoped identity, incomplete observation and resource exhaustion. Preserve original identity and explicit incomplete/unknown result. A diagnostic or transport success cannot replace a qualifying owner result. Exact public error mapping remains scoped to owner contracts.

# Serialization

Retain declared schema and profile revision, original scoped operation identity, source metadata kind, opaque owner evidence reference, exact typed values and completeness status. Explicit absent, invalid, null and exact zero differ where meaningful; preserve amount currency/unit and original edition. Diagnostic status contains no raw credentials or protected contents.

# Testing

**Proposed; NotRun.** Session M1 with checkpoint recording two of three expected records remains incomplete, not failed or new session. Compare named fixture scope, version and independently supplied owner result references; no actual runtime acceptance claimed.
