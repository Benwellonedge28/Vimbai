# Independent Accounting reconciliation boundary — Batch 212

Decision: Accounting is reconciled on its own, not as an extension of Common. Freeze all existing Common and Ledger Core documents. This is a scope transition, not implementation or readiness admission.

## Ownership and entry conditions
Accounting owns recognition, measurement policy, reporting orchestration, closing controls and consumer error handling. Common owns foundational types and numerical/reference contracts. Ledger Core owns authoritative posting invariants. Other domains retain their own business facts. No reverse dependency or duplicate Money type is permitted.

## Independent work sequence
1. Refresh repository baseline and inspect Accounting tree and existing design before proposing changes.
2. Reuse the 43 historical module assessments as evidence, not as a complete Accounting design or compiler proof.
3. Reconcile Accounting internal ownership and public interfaces, then dependencies on other crates.
4. Specify consumer fixes, provider-dependent migrations and historical compatibility independently.
5. Verify Rust regression, integration, concurrency, offline replay and recovery before readiness admission.

Any missing foundational capability is a blocker requiring separate approval; do not amend Common. No production code changed, no Rust tests run. This batch is an archive-based scope handover; no fresh repository retrieval.

## Historical evidence index (immutable)
- `common/rust/crates/common/assurance/ACCOUNTING-AUTHORITATIVE-COMMON-CONTRACT-BINDING.md` — SHA-256 `54a6ca42a47e4cb6fe8ec50c2ab9074597a0130119f4524a8723b1dc2647b8e0`
- `common/rust/crates/common/assurance/ACCOUNTING-COLLECTIVE-CONSUMER-RECONCILIATION.md` — SHA-256 `1f285f00367dafcd8c5544f25263c8432cd243020439b39e378a4aab16cf031a`
- `common/rust/crates/common/assurance/ACCOUNTING-COMMON-SOURCE-QUALIFICATION-01.md` — SHA-256 `d8b7f4be10e9acd47b2c1f1c10eb73313cac9b01c182e11276246eacd82fd304`
- `common/rust/crates/common/assurance/ACCOUNTING-COMMON-SOURCE-QUALIFICATION-02.md` — SHA-256 `55181db20689fea95911f7bd56f5db5fda415d69ceec6cfd1b24fbca0a9404e4`
- `common/rust/crates/common/assurance/ACCOUNTING-COMMON-SOURCE-QUALIFICATION-03.md` — SHA-256 `f07c460e7cf7a0fb2b2395ea32eb60d0ec78ecf2ef8abd0118d246fe1179b714`
- `common/rust/crates/common/assurance/ACCOUNTING-COMMON-SOURCE-QUALIFICATION-04.md` — SHA-256 `3fa680b5a29ccb026711b60fb2115f2fbf15559aa1c4a17744987f7737b56536`
- `common/rust/crates/common/assurance/ACCOUNTING-COMMON-SOURCE-QUALIFICATION-05.md` — SHA-256 `7decff21184d046c6aad94ab8a994fea69be268ce3dca5e055f66333bafe3f6d`
- `common/rust/crates/common/assurance/ACCOUNTING-COMMON-SOURCE-QUALIFICATION-06.md` — SHA-256 `6fde4f91d37eec1d8eb6e15714885c0c1bc9d8a215b0a6cb454a1042b1721119`
- `common/rust/crates/common/assurance/ACCOUNTING-CONSUMER-CORRECTIVE-SPECIFICATIONS.md` — SHA-256 `9cf7da7fc865d4285bc6d40d6f000b3fbe8e41dbec24bd148789a5c9f690d882`
