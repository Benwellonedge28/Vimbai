# vimbai_common crate architecture

D2 candidate. Source root rust/crates/common; pinned commit 0801fdb6807c99f985a6a8ace878cf9de42345c6. Authority: shared financial and calculation primitives, not ledger posting, identity issuance, database transactions, fiscal policy approval or deployment key custody. Source directory contract: src/DESIGN.md. Manifest contract: Cargo.toml.md. File contracts remain sole owners of detailed algorithms.

## Public boundary and deployment
Consumers receive validated values, immutable policy snapshots and typed failures. Application composition supplies local clock, entropy, registry and key services; pure calculation never performs hidden I/O. Preserve Safe Rust first-party enforcement; review transitive dependencies separately. Workspace dependency versions and feature flags require actual workspace manifest and lockfile audit. No mandatory central network or country default. Independent deployments maintain their own approved policy snapshots and local unit namespaces. Cross-deployment import validates identity and revision rather than trusting matching strings.

## Implementation sequence
First reconcile Money, dates, hash, IDs and clock contracts with wire schemas and callers. Then catalogue and currency resolution, document valuation, FX and ledger replay. Finally migrate approximate analytics and public exports. Introduce versioned adapters before removing old APIs; never silently change posted values. Record source/target digest, migration result and rollback plan. Test against durable database adapters for financial persistence; this crate does not assert transaction guarantees. No secret logging, no implicit money transfer, no arbitrary business ceilings; explicit bounded execution for untrusted inputs.

## Acceptance
1. Workspace builds on supported targets with approved features.
2. All source modules and manifest mapped to contracts.
3. Every public interface has inventoried consumers and compatibility tests.
4. Historical calculations replay with original revisions after upgrade.
5. Offline operation needs no remote service.
6. Security and resource conformance evidence reviewed before D4/D5.

Outstanding: workspace manifest, nested instructions, actual consumer graph, wire contracts and runtime tests. This consolidation is proposed, not frozen.
