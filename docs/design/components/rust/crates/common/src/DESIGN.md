# Common source directory authority

D2 candidate. Pinned repository commit 0801fdb6807c99f985a6a8ace878cf9de42345c6. The inspected lib.rs declares twelve modules: clock, currencies, dates, document_money, fx, hash, ids, iso_currencies, ledger, money, normal, numbers. Each has a corresponding file specification in this directory. lib.rs owns public exports; Cargo.toml.md owns dependency contract. This is a directory integration contract, not a second definition of their APIs.

## Dependency order
Money and dates provide exact values; clock provides observed time evidence; hash and ids provide separate digest and identifier primitives. iso_currencies supplies immutable catalogue data; currencies resolves definitions and quantization; document_money validates document valuation input; fx consumes approved rates and monetary definitions; ledger replays validated scoped events. numbers and normal are approximate analytics only. lib.rs exposes approved interfaces and transitional bridges. No dependency on storage, network or application services; inject snapshots, entropy and clock providers from composition root. Do not introduce reverse dependency from Money to currencies or from dates to fx.

## Integration invariants
All persisted financial values use exact decimal wire contracts, explicit unit and revision. Missing/invalid/zero are distinct. Approximate analytics results cannot directly post. User-provided effective dates are distinct from trusted audit time. IDs are not bearer credentials. Digest is not authentication. Secret resolution moves to deployment key authority; compatibility bridge is restricted and removed only after consumers migrate. Shared error codes are stable and redacted. Pure operations have explicit resource budgets where input size drives work; no global mutable policy. Restore preserves revisions and historical calculations. Offline tests use injected deterministic providers.

## Acceptance
1. All declared modules have source-specific contracts.
2. Dependency graph is acyclic at compile-time and has no storage dependency.
3. Exact/approximate boundary enforced by types and tests.
4. Cross-module currency/date/rate replay is deterministic.
5. Legacy bridges have inventoried consumers and migration gates.
6. Fuzz, property, concurrency and resource tests pass before freeze.

Actual consumer graph, workspace manifest and nested instructions remain unverified. No claim of D4 or freeze.
