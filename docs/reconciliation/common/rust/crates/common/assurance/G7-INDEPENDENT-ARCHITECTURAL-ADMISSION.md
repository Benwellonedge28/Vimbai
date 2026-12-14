# Batch 177 — G7 architectural admission and implementation handover

Status: internal design review only; independent admission not performed. Baseline: Batch 176 archive, verified SHA-256 manifest. No fresh repository fetch, Rust execution, or approval. This document does not authorise implementation or release.

## Immutable gate evidence index
The digests identify the exact inherited design documents, not executable evidence.

| Gate | Design evidence | SHA-256 | Status |
|---|---|---|---|
| G1 | `assurance/G1-NUMERICAL-PACKAGE-QUALIFICATION.md` | `1a3a141e9b2983b5bdd1f6837edf5260048dad9c44c07dbb19b2102cbfb7d6d4` | Open |
| G2 | `assurance/G2-EXACT-MONEY-WIRE-QUALIFICATION.md` | `d4eb7bd1af205397218f9d087d997f8ee2e49dc9b249a5e46722eff8914a3df9` | Open |
| G3 | `assurance/G3-COLLECTIVE-INTERFACE-BINDING-REGISTER.md` | `8368922af2e9b3cd48ca4652d151e8261eb9393d0bfea9768de721dacc615c58` | Open |
| G4 | `assurance/G4-SPECIALIST-CONFORMANCE-QUALIFICATION.md` | `054d80af86ce47340b650b01dcf5e1f1fe5364710a41d7b4cf1606deee98cbbd` | Open |
| G5 | `assurance/G5-CONSUMER-COMPATIBILITY-MIGRATION-QUALIFICATION.md` | `64f108424157fd5171c2888304586e476f48cc95b2220b50f6517c1f4e30d2a7` | Open |
| G6 | `assurance/G6-OPERATIONAL-RESOURCE-ASSURANCE.md` | `abf055ea8fa787e69ac6389c5b8e38f08c8697c1b56ccddcc6a0ca0c49cee030` | Open |

## Admission decisions
| Decision | Required evidence | Reject when |
|---|---|---|
| G1 numerical ownership | Approved dispositions for 15 candidates, actual Cargo graph and unique type owners | Competing representations or unqualified features |
| G2 monetary correctness | Rust signed allocation, zero division, exact wire and historical fixtures | Nontermination, silent zero or loss of digits |
| G3 interface binding | 312 individual implementation evidence records; qualified actual imports | Missing provider or prohibited reverse dependency |
| G4 specialist conformance | Independent expected results and executed suites for 16 specialists | Required tests skipped or unbounded approximation |
| G5 consumer compatibility | Complete call-site inventory and qualified cohort cutover | Unknown consumers or unexplained financial differences |
| G6 operational assurance | Measured resource, cancellation, portability and concurrency evidence | Overcommit, partial publication or unsupported target |
| G7 independent review | Reviewer identity, scope, evidence digest, explicit decision | Self-certification or any applicable gate open |

## Implementation handover sequence
1. Obtain explicit implementation authorisation and refresh repository HEAD, workspace manifests and call-site inventory. Record immutable baseline and differences from pinned source.
2. Resolve G1 candidate ownership and G2 Money corrections in existing package; preserve public compatibility. Do not introduce V2.
3. Bind G3 interfaces incrementally, compile each dependency slice, qualify errors and resource budgets. Do not admit the 135 candidate edges automatically.
4. Implement specialist semantics and Rust conformance in dependency order. Qualify migration cohort by cohort; no shadow writes to authoritative records.
5. Execute G6 measurements throughout; qualify supported targets and reproducible builds.
6. Submit immutable evidence to an independent reviewer. No release while any applicable gate remains open.

## Evidence record contract
Every implementation claim requires: contract ID, canonical path, source commit, source digest, toolchain, target, feature set, lockfile digest, fixture edition and digest, exact command, result and log digest, reviewer identity and decision. For benchmarks include workload, hardware, resource policy and measured distribution. For migration include old/new edition, read-only comparison, approved differences and recovery evidence. Missing evidence is not a pass. A change to source or relevant dependency invalidates affected evidence pending impact review.

## Scope and blockers
487 canonical paths remain the design baseline; 15 proposed numerical paths are not admitted. 312 assessed prerequisites are not implementation-verified closures. Nine known consumer cohorts are not a complete call-site inventory. Preserve all 17 Ledger Core documents byte-for-byte; no reverse Common dependency. Historical findings and decisions remain traceable, not certified closed. No independent reviewer has approved this design. No new canonical source paths or dependency edges are admitted by this batch.
