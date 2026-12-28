# Batch 170 — Collective consistency decision register

Archive-based review of Batch 169. All decisions below are proposed precedence rules, not implementation approval. Historical documents remain intact; apply these rules when resolving conflicting proposals. No fresh source or Rust execution.

| Conflict | Proposed controlling decision | Required evidence | Gate |
|---|---|---|---|
| 487 canonical versus 502 combined paths | Keep 487 canonical; 15 candidates require separate admission | Owner approval, exact path and feature graph | G1 |
| Money versus CurrencyAmount | Preserve existing Money representation; currency-qualified amount composes Money, never replaces it | Rust type identity and consumer compilation | G1/G2 |
| Bounded versus Enclosure | One uncertainty representation with aliases or views only after type review | Single owner, conversion and bound tests | G1 |
| Legacy fallback versus strict APIs | Preserve compatibility at named adapter boundary; strict paths return typed failures | Call-site inventory and negative tests | G2/G5 |
| Six-decimal wire versus internal precision | Wire edition defines boundary; internal exact value is not silently quantised | Exact lexical round trips and residual tests | G2 |
| 573 baseline versus 135 candidate edges | Neither graph is actual imports; candidates remain unadmitted | Cargo, module, semantic and test graphs separately checked | G3 |
| 312 assessed versus closed | Assessment coverage is not closure; all 312 remain open | Owner approval and executable evidence per row | G3 |
| Shared harness versus specialist tests | Harness executes; specialist owns expected semantics; fixtures never production data | Independent vectors and target runs | G4 |
| Historical bytes versus canonical migration | Retain original bytes and edition; new encoding only through explicit migration | Historical replay and digest comparisons | G5 |
| Resource limits versus unlimited operation | Caller-configurable budgets; checked arithmetic; no silent truncation | Exhaustion, cancellation and concurrency tests | G6 |
| Reference checks versus Rust correctness | Reference checks are supporting evidence only | Pinned Rust toolchain, target, features and results | G7 |
| Common versus Ledger Core | Common supplies primitives; no reverse import or authoritative posting | Actual dependency graph and integration tests | G3/G5 |

## Implementation entry sequence

1. Freeze current source baseline and inventory public exports and consumers. Obtain explicit implementation approval.
2. Correct existing Money termination, conservation and lossless decoding with regression tests before migrating callers. Preserve historical records.
3. Qualify numerical ownership, package features and candidate extensions; approve exact interfaces before dependent changes.
4. Bind each original prerequisite to actual symbols or explicit external evidence; distinguish semantic, assembly and verification relationships.
5. Implement specialist providers in dependency order with independent Rust vectors and negative cases.
6. Migrate consumer cohorts individually with rollback and historical replay evidence; do not rewrite Ledger Core.
7. Collect operational evidence throughout; independent release review must explicitly approve every applicable gate.

## Evidence record contract

For each original anchor retain exact row identity, consumer path, provider path or external owner, interface edition, commit, toolchain, target, features, fixture digest, test result, reviewer and approval state. Missing evidence means open. Do not infer approval from document presence.

## Coverage audit

312 unique original rows, each occurring exactly once across 19 individual assessment documents. 487 canonical identifier/path pairs agree between master and public interface register. No semantic closure inferred. All seven gates remain open.


## Batch 178 — Implementation work-package routing

See `common/rust/crates/common/assurance/FILE-LEVEL-IMPLEMENTATION-WORK-PACKAGES.md`. All 487 canonical identifier/path pairs match the inherited schedule; each work item retains its original acceptance counterexample. Twelve inherited conflict decisions remain proposed; no supersession or approval inferred. Nine baseline waves and 28 hypothetical waves remain provisional. No fresh source or Rust execution; all gates open.


## B406 — Consolidated amendment ballot (proposed, not admitted)

This is the single review entry for AM402-01–08 and AM404-01; earlier evidence remains historical. Three proposed paths are absent from the 487 canonical path inventory. Check against the separate candidate inventory before assigning IDs; do not infer three net-new candidates or renumber existing contracts.

| Decision | Required disposition | Acceptance before implementation admission |
|---|---|---|
| AM402-01 | Quantity value leaf; FC-178 selective reexport | CA401-01–03,06,12; exact magnitude and immutable qualified unit evidence; conversion and allocation remain external to leaf |
| AM402-02 | Probability value leaf; FC-338 selective reexport | CA401-04–06,12; exact rational or certified enclosure, no clipping; FC-339 vector validation remains separate |
| AM402-03 | FC-002 versioned grammar | CA401-07; reject ambiguous syntax; preserve historical grammar |
| AM402-04 | FC-004 complete checked arithmetic | CA401-08; exact rational division, typed zero denominator |
| AM402-05 | FC-018 budgeted bounds | CA401-09,12; ordered bounds, explicit precision, no dependency on Probability |
| AM402-06 | FC-157 historical currency context | CA401-10; effective and knowledge cutoffs, no ambient latest edition |
| AM402-07 | FC-209 temporal classification | CA401-11; effective date bound to edition |
| AM402-08 | NP-01–10 normative precedence | Owner ratification; preserve historical evidence and canonical authority |
| AM404-01 | Generic rational allocation leaf | B404/B405 model evidence plus independent Rust tests, byte-key ordering, budget and cancellation, adapter conservation |

### Provider and assembly binding review

- FC-006: `src/numeric/integer/checked.rs`. Existing canonical path confirmed; symbol admission remains open.
- FC-008: `src/numeric/fractions/rational.rs`. Existing canonical path confirmed; symbol admission remains open.
- FC-018: `src/numeric/approximation/error_bounds.rs`. Existing canonical path confirmed; symbol admission remains open.
- FC-050: `src/errors/resource.rs`. Existing canonical path confirmed; symbol admission remains open.
- FC-052: `src/errors/validation.rs`. Existing canonical path confirmed; symbol admission remains open.
- FC-102: `src/validation/resource_budget.rs`. Existing canonical path confirmed; symbol admission remains open.
- FC-169: `src/units/conversion/contextual.rs`. Existing canonical path confirmed; symbol admission remains open.
- FC-170: `src/units/conversion/linear.rs`. Existing canonical path confirmed; symbol admission remains open.
- FC-172: `src/units/dimensions/algebra.rs`. Existing canonical path confirmed; symbol admission remains open.
- FC-175: `src/units/identity/registry.rs`. Existing canonical path confirmed; symbol admission remains open.
- FC-177: `src/units/quantities/allocation.rs`. Existing canonical path confirmed; symbol admission remains open.
- FC-178: `src/units/quantities/mod.rs`. Existing canonical path confirmed; symbol admission remains open.
- FC-338: `src/statistics/probability/mod.rs`. Existing canonical path confirmed; symbol admission remains open.
- FC-339: `src/statistics/probability/weights.rs`. Existing canonical path confirmed; symbol admission remains open.
- FC-035: `src/monetary/allocation/proportional.rs`. Existing canonical path confirmed; symbol admission remains open.
- FC-036: `src/monetary/allocation/weighted.rs`. Existing canonical path confirmed; symbol admission remains open.
- FC-037: `src/monetary/allocation/remainder.rs`. Existing canonical path confirmed; symbol admission remains open.
- FC-038: `src/monetary/allocation/reconciliation.rs`. Existing canonical path confirmed; symbol admission remains open.
- FC-016: `src/numeric/rounding/quantization.rs`. Existing canonical path confirmed; symbol admission remains open.
- FC-017: `src/numeric/rounding/residual.rs`. Existing canonical path confirmed; symbol admission remains open.

Quantity and Probability must not import their own facade; use qualified leaf paths. Quantity may carry a validated unit reference without a direct registry import; distinguish semantic evidence from imports. Probability's enclosure is presently Decimal-bounded under FC-018; exact Rational alternative is separate, and generic Enclosure<T> is not an approved signature. Do not silently widen FC-018. FC-339 may consume scalar values only after symbol-level review.

Allocation leaf uses FC-006/008 and FC-102 candidates; FC-006 currently specifies checked_add and FC-008 Rational::new, not complete quotient/remainder, comparison or rational arithmetic. Those operations require explicit provider contracts before claiming executable binding. FC-016/017 are conditional decimal adapters, not mandatory rational dependencies. FC-037 must adapt generic ordering to RecipientId, not be imported by the generic leaf. FC-035/036 retain Money validation; FC-038 independently checks conservation; FC-177 retains unit validation. NumericError and WorkBudget are candidate symbols, not verified exports. No public export for the generic leaf; actual private module declaration location requires inventory review.

Approval transaction: resolve candidate path collisions, assign stable IDs only on approval, update inventory and affected signatures/work packages, separate assembly/import/evidence graphs, update affected G3 rows without erasing original identities, regenerate manifest, then review FZ-03–06. Design approval is not implementation approval. No new edges or IDs admitted here. All nine decisions pending; all twelve CA401 obligations remain unexecuted. No fresh repository inspection or Rust execution.


## B407 — Numerical completion

Extend AM402-04 to FC-006/008 and AM402-05 to qualified generic enclosure construction; see numerical signature reconciliation B407. No additional amendment IDs, contracts or edges admitted. Three candidate paths absent from canonical inventory; noncanonical inventory reconciliation remains open.


## B409 — Consolidated approval ballot and closure conditions

This section is the proposed controlling review entry, not owner approval. B406 ballot is retained; B407 extends AM402-04 to FC-006/008 and AM402-05 to generic bounds; B408 reconciles the 15 conditional and three proposed paths. Resolve the following stale historical wording explicitly: B170's 502 combined paths is historical (487+15); current planning inventory is 505 (487+15+3). B170's single uncertainty representation does not imply Bounded and Enclosure are aliases: input admissibility and result containment are different invariants. Share ordered-bound machinery only if semantics remain distinct. B243's archival-draft description of COMMON-DESIGN.md refers to the old version; the B389 consolidated candidate is not frozen.

| Ballot | Proposed disposition | Design acceptance evidence still required |
|---|---|---|
| AM402-01 | Quantity leaf, FC-178 facade | Exact magnitude representation, validated unit reference and edition, conversion and allocation adapters, CA401-01–03/06/12 |
| AM402-02 | Probability leaf, FC-338 facade | Exact rational or certified enclosure, scalar versus weight validation, CA401-04–06/12 |
| AM402-03 | FC-002 grammar edition | Explicit grammar identity and historical decoding, CA401-07 |
| AM402-04 | FC-004/006/008 checked arithmetic | Complete signature set, quotient convention, exact division, comparison, CA401-08 |
| AM402-05 | FC-018 generic enclosure | Qualified bound trait, ordered construction, containment evidence separate, CA401-09/12 |
| AM402-06 | FC-157 cutoff context | Effective and knowledge time bound to immutable snapshot, CA401-10 |
| AM402-07 | FC-209 temporal validation | Explicit effective date and edition validity, CA401-11 |
| AM402-08 | NP-01–10 | Ratify precedence and consumer independence; resolve conflicting historical wording |
| AM404-01 | Internal rational allocation leaf | Exact quantum, stable byte keys, conservation, budgeted arithmetic, adapter ownership; B404/405 reference evidence |
| Separate conditional inventory | 15 numerical extension paths | Independent admission, feature graph and provider ownership; no automatic approval through above ballot |

Owner may approve design direction, reject, or request revision per row. Direction approval alone does not admit paths or symbols. A subsequent atomic design amendment must assign stable new IDs only where authorized, update affected FC/PI/work packages, resolve exact types and imports, preserve old row identities and regenerate digest index. No renumbering. Design freeze requires closure of FZ-03–06 and digest-bound FZ-07 approval. Implementation evidence (Rust compilation, tests, resource assurance, migration) remains separate; all seven G gates remain open. No fresh repository inspection.


## B411 — atomic amendment qualification delta

AM402-03/06/07 and AM402-04/05 related monetary comparison are refined in the three existing signature registers. FC-029 budget change is a subordinate interface correction, not a tenth architecture decision. FC-166, FC-215 and FC-221 budget propagation remains an explicit prerequisite; no implied admission. FC-003 candidate binding and FC-160 relevance require G3 review. FC-105/249 compatibility adaptation and FC-129/123/158/208 selective exports require signature coherence checks. Owner approval must cover the exact amended declarations, compatibility disposition and provider bindings together; approval of design direction alone is not implementation admission.


## B412 — atomic provider amendment supplement
AM402-06 includes FC-157/166 and selective exports FC-158/165; AM402-07 includes FC-209/215/221 and selective exports FC-208/214/222. Existing work-package routes FC-157→166, FC-209→215/221 and FC-215→221 confirmed. FC-157→160 retained for review, not admitted or deleted. Budget authority and typed error conversions require G3 qualification; no new edge admitted. Approval must cover provider and adapter signatures together, plus visibility and migration; no silent signature replacement or permanent unbudgeted wrapper. Acceptance cases (not executed): zero budget; exhaustion after partial traversal; shared nested budget; historical code reuse; future knowledge exclusion; split successors; leading zeros; incompatible snapshots; deterministic retry with sufficient budget; compile visibility and legacy migration. Existing nine amendments remain pending; this supplement is not a tenth amendment.


## B418 — Error placement

AM418-01 proposed: nineteen namespace-local errors.rs definitions listed in SHARED-ERROR-PROPAGATION-QUALIFICATION.md B418. This is a tenth pending amendment, not admission; retain nine previous amendments. Approve placement, visibility and cause mapping before graph revision.


## B420 - Package interpretation ballot refinement

AM402-08 includes the B420 package precedence clause index in freeze qualification. Root-internal default; standalone proposals conditional; preserve functional scope and public compatibility. No new Cargo package or edge. Ratification remains pending.


## B421 — Foundational error variant qualification

Exact representative enum sets extracted from foundational signature reconciliation; six proposed typed resource wrappers, ResourceError unchanged, SequenceError canonical FC-063 placement identified. Recommend withdrawal of redundant B418 sequence error path on ratification; historical 37-candidate inventory retained (36 if withdrawal approved). Generic comparison and streaming finalization cost obligations refined. MoneyError and specialist exact variants remain open. No gate closure, new edge, repository refresh or Rust compilation.


## B423 — Approval package refinement

NumericError and AllocationError minimum semantic categories and all 25 representative declarations are now indexed in SHARED-ERROR-PROPAGATION-QUALIFICATION.md. Proposed direct resource lifting and typed numerical causes require G3 review. FC-007/011/020 conservative budget signatures remain pending; FC-014/015/019 exemptions require bounded-cost evidence. AM418-01 and AM404-01 remain pending; no new amendment or candidate path. Specialist exact enum mappings remain open.
