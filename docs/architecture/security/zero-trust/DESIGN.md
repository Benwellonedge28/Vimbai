# Zero-trust enforcement architecture
Status: D2 candidate, D4 target; unclaimed local draft. Authority: ../DESIGN.md and ../../DESIGN.md. Dependencies: identity, RBAC, ABAC, Book scope, transactional storage, audit, threat modelling. No new runtime authority is introduced by this document.

## Evidence and ownership
Pinned commit 0801fdb6807c99f985a6a8ace878cf9de42345c6. Inspected rust/RBAC-ABAC.md (df3852fb2d7c6fb1978c2b5eeccd7264319bf710), access-control/abac/src/lib.rs (ac0bec7b609eff0d7411d879a24034c01ee9a0a8), access-control/rbac/src/lib.rs (1ca7abd0c7bfc68858f7bdfe744a1193adeb68f7), domains/security/src/lib.rs (d3d70d4426f3d84f6891247fb4287e20e33767a9), domains/security/src/zero_trust.rs (24d9da3e1669bfb46a358e6e7b57eee0cc80d2a2). Paths under rust/crates/platform or rust/crates as appropriate. RBAC owns role grants; ABAC owns attribute rules; security domain owns Book policy and decision evidence; enforcement adapter owns request binding and commit gating. Identity owns verified claims. Neither network location nor UI permission rendering grants authority.

## Lifecycle
Authenticate at boundary, resolve trusted scope and resource, acquire coherent policy and revocation snapshot, evaluate all applicable gates, verify obligations, bind decision to operation, enforce at resource owner, commit with audit evidence. Internal calls and offline replay follow same contract. Public resources require explicit public policy; absence is denial. Local sovereign authorities remain usable without central service. Federation requires explicit scoped trust and cannot override local denial. No implicit transfers. Threats include forged claims, stale grants, confused deputy, cross-Book leakage, incomplete policy reads and audit suppression. See enforcement.md and migration.md for normative proposed behavior.

## D4 blockers
Read actual identity, store, policy engine internals, runtime routes and nested instructions; reconcile exact shared types, transactional capability and all consumers. Resolve authority with existing ABAC default-allow compatibility. No claim of runtime enforcement or completed D4. Freeze only after dependency and acceptance review.
