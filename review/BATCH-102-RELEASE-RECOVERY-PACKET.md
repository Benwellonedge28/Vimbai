# Batch 102: release and recovery evidence packet

Design only, NotRun. This packet adds explicit candidate-bound decision tests to the existing [Batch 077 release qualification](BATCH-077-RELEASE-QUALIFICATION-HANDOFF.md), [Batch 087 migration/restore](BATCH-087-HUSTLE-RELEASE-HANDOFF.md) and [Batch 101 depth review](BATCH-101-READINESS-DEPTH.md). It does not deploy anything or authorize a restore over live data.

## Release decision order

1. Seal the candidate tuple: complete source commit and tree, artifact index and platform digest, policy/config revision, build identity, target adapter and schema compatibility, approved feature flags, and exact required case list. No evidence inheritance from a mutable image tag or a moved branch.
2. Require target-specific executed cases. Pinned source already includes separate structural workflow checks and backend tests with dependency-conditioned skips. Structural source proof, executed integration proof and authorized activation are distinct.
3. For protected migrations, establish explicit verify-only runtime and an independently approved migration runner. Fence old and new writers; resolve all possible early effects on original operation identities. Recover only at exact source/target scope; prove archived bytes and actual readback offline before claiming recovery.
4. Recheck running platform digest and exact scope with nonmutating witness. Use separately qualified flags for local capture, inert draft and financial posting. Capability publication and stage success cannot activate protected work in another scope.
5. Rollback decision: compatible reader and scoped post-cut evidence → allow compatible routing only while fenced; unsupported previous writer, unknown effect or unresolved cut → hold or approved roll-forward. Never overwrite a live Book, delete committed drafts, or rewind Ledger journals as part of deployment rollback.

Pinned-reference context: [CI](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/.github/workflows/ci-main.yml), [Postgres test source](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/adapters/database/tests/postgres_store.rs), [migration planner](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/adapters/database/src/migrations.rs), [rollback workflow](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/.github/workflows/cd-rollback.yml). These are source references, not executed receipts.

See the [48 explicit test cases](BATCH-102-EXPLICIT-FIXTURES.md). Preserve earlier permissions, original paths and compatibility; no code, workflow execution, network transactions or PR included.
