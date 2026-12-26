# Batch 213 — Common-only implementation entry evidence checkpoint

Scope: frozen Common architecture; Accounting independent. No production edits or Rust execution. Fresh retrieval at pinned commit `20489782b237c1f0b01303cb5a7a3be3f03eb7d7`, not a refreshed HEAD.

## Source observations
- `rust/crates/common/Cargo.toml`, blob `e18af7884027933ae32f74721af173324037c3f8`: package vimbai_common; workspace-inherited metadata; serde, serde_json, bigdecimal only; no local features table. Preserve package identity. Resolve actual workspace features before implementation.
- `rust/crates/common/src/lib.rs`, blob `73ad8040a697df04af553b24bb660f5b624d1a4a`: forbid unsafe_code; 12 public modules (clock, currencies, dates, document_money, fx, hash, ids, iso_currencies, ledger, money, normal, numbers); reexports service_id, Money, MoneyError; seven public root functions. Existing tests are source evidence only.
- py_round formats with caller-supplied precision then parses with fallback to input. Existing resource and compatibility contracts govern qualification; do not silently change legacy rounding semantics. py_round2 fixes two decimals and is not universal currency policy. favorable_adverse maps zero to Adverse; preserve legacy behavior until qualified migration. secret_from trims values and selects VIMBAI_JWT_SECRET before JWT_SECRET; retain compatibility until the existing ownership handover is qualified. Do not log secrets.

## Entry checkpoints (all open)
| Checkpoint | Evidence required | Reject if |
|---|---|---|
| E1 authority | Explicit implementation approval and refreshed HEAD | Unapproved source edits or stale commit |
| E2 package | cargo metadata --locked --format-version 1; resolved features and targets | Reverse dependency or duplicate foundational type |
| E3 baseline | cargo test --locked -p vimbai_common; record actual failures | Missing logs or baseline silently changed |
| E4 compatibility | Existing exports and consumer inventory matched to compiled usage | Unexplained removed exports |
| E5 work packages | Existing 487 canonical contracts and 15 conditional candidates, owner-approved sequence | Candidate treated as admitted |
| E6 verification | Existing G1–G7 evidence requirements, independent reviewer | Design-only evidence presented as executable proof |

Run commands from rust workspace only after approval and toolchain availability. Record commit, lock digest, rustc/cargo versions, target, features, command, exit status and log digest. Baseline failures are findings, not permission to change other crates. No new Common contracts or dependency admissions. Accounting-specific defects belong to independent Accounting reconciliation.

## Inherited gate evidence (current archive digests, not test results)
- `G1-NUMERICAL-PACKAGE-QUALIFICATION.md` — `1a3a141e9b2983b5bdd1f6837edf5260048dad9c44c07dbb19b2102cbfb7d6d4`; open.
- `G2-EXACT-MONEY-WIRE-QUALIFICATION.md` — `d4eb7bd1af205397218f9d087d997f8ee2e49dc9b249a5e46722eff8914a3df9`; open.
- `G3-COLLECTIVE-INTERFACE-BINDING-REGISTER.md` — `8368922af2e9b3cd48ca4652d151e8261eb9393d0bfea9768de721dacc615c58`; open.
- `G4-SPECIALIST-CONFORMANCE-QUALIFICATION.md` — `054d80af86ce47340b650b01dcf5e1f1fe5364710a41d7b4cf1606deee98cbbd`; open.
- `G5-CONSUMER-COMPATIBILITY-MIGRATION-QUALIFICATION.md` — `5b51609b6340af3704d2822cc9a1e253c61c9cf936db7ca045cb63397a5a2927`; open.
- `G6-OPERATIONAL-RESOURCE-ASSURANCE.md` — `abf055ea8fa787e69ac6389c5b8e38f08c8697c1b56ccddcc6a0ca0c49cee030`; open.
- `G7-INDEPENDENT-ARCHITECTURAL-ADMISSION.md` — `0270e3c8e0b87dd42d2dfb8223620963aad8e2afacec72e65ba757bcc824c036`; open.
