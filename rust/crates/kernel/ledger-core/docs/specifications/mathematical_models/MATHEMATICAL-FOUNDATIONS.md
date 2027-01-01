# Vimbai Ledger Core — Mathematical Foundations

## As built, 2027-01-01

This section states what the code and tests show today. The design below it is kept as written.

### Purpose

The arithmetic the ledger's rules rest on, so that each rule can be checked by hand. Requirements: sections 14 to 20, 51 and 59 of
[RECONCILED-REQUIREMENTS.md](../../../RECONCILED-REQUIREMENTS.md).

### Number system

Amounts are elements of the decimals D = { m · 10⁻ˢ : m ∈ ℤ, s ∈ ℕ } as Common `Money` holds them, with exact addition, subtraction
and comparison. The journal restricts to D₆ = { m · 10⁻⁶ }: an amount with a nonzero digit past the sixth place is not in D₆ and is
refused, never mapped into it (LC-003, LC-004). Trailing zeros do not change an amount: 25 = 25.00 = 25.000000.

No binary fraction is used at any step (LC-002). Addition in D is associative and commutative, so a sum is the same in any order and
over any grouping; `sums_a_long_column_without_drift` checks this over long columns.

### Signed movement

A line ℓ = (a, k, d, c, δ) has account a, currency k, debit d ∈ D₆, credit c ∈ D₆ and dimensions δ, with d ≥ 0, c ≥ 0 and exactly one
of d, c above zero. Its signed movement is μ(ℓ) = d − c.

### Conservation

For an entry E and currency k: Σ_{ℓ ∈ E, k(ℓ) = k} μ(ℓ) = 0 (LC-001). Because the sum is exact, "balanced" has no tolerance: a difference
of 10⁻⁶ is unbalanced at any size (`the_smallest_difference_is_out_of_balance_at_any_size`).

### Balances

For account a and currency k, B_n(a, k) = Σ_{i ≤ n} Σ_{ℓ ∈ E_i, (a,k)} μ(ℓ). Then B_m = B_n + Σ_{n < i ≤ m} (…), which is what lets a kept
balance be moved forward by the later entries alone; `kept_balances_move_forward_with_only_the_new_entries_and_are_checked_against_the_entries`
checks B_m computed both ways agrees.

### Reversal as a multiset

Let key(ℓ) = (a, k, d, c, δ). The mirror of ℓ is (a, k, c, d, δ). A reversal R of E is valid iff the multiset { key(ℓ) : ℓ ∈ R } equals
the multiset { mirror(ℓ) : ℓ ∈ E }. Multiplicity counts: two equal lines in E need two equal mirrored lines in R (LC-014). It follows
that for every (a, k), the effect of R is minus the effect of E, so E and R together move nothing.

### Currencies

Amounts in different currencies are in different groups and are never added. A conversion is a separate, stated fact (a rate and its
source), made by Accounting, not an operation of the kernel.

### Allocation (open)

An allocation of x ∈ D₆ into parts p₁..pₙ ∈ D₆ must satisfy Σ pᵢ = x exactly, with any residual placed by a stated rule rather than
dropped (LC-018). `monetary/allocation` is not built.

### Digests

A commitment is SHA-256 over canonical bytes that encode every fact once with its field number, type and length. Two different sets
of facts give different bytes, so equal digests mean equal facts up to SHA-256's collision resistance, which is assumed, not proved here.

## The design

**Status:** proposed normative design; implementation and independent qualification pending.

**Authority:** `LEDGER-DESIGN.md`, sections 14–20, 51, 59; latest alias dispositions control physical paths.

## Purpose and scope

Specify exact decimal conservation, signed movements, multiplicity, allocation residuals and currency constraints using Common Money.

## Specific contract and counterexample

Use Common Money for finite exact decimal amounts. For each applicable balanced group, Σ debit = Σ credit exactly. For allocation of A, Σ allocated amounts + explicitly accounted residual = A. Exact reversal compares multisets of swapped debit/credit movements, not merely totals. Nonterminating rational conversion requires explicit quantisation evidence; never approximate silently.

## Ownership and assumptions

Common owns exact primitives; ledger-core owns financial predicates and commitment semantics; Database owns durable execution; Application composes authoritative context. External policy, identity, transport and replication are not reimplemented here. Historical evidence is interpreted using its original approved profile.

## Detailed normative requirements

The following retained source sections provide the complete applicable parent requirements. Their original numbering is intentional for traceability; later parent reconciliation decisions take precedence over superseded physical paths.

## 14. Exact monetary integrity

| File under monetary/ | Contract |
|---|---|
| mod.rs | Exact monetary contract exports. |
| contract.rs | Common Money as sole authoritative representation. |
| amount_validation.rs | Reject malformed or unsupported monetary values; no default zero. |
| exact_totals.rs | Single authoritative exact accumulation using Common arithmetic. |
| comparison.rs | Exact equality and ordering using Common. |
| sign.rs | Conventional movement sign checks; reuse invariant rules. |
| conservation.rs | Verify exact equality of supplied totals. |
| precision/mod.rs | Precision evidence checks. |
| precision/representation.rs | Validate exact decimal representation via Common. |
| precision/scale_constraints.rs | Validate explicit versioned boundary constraints, not universal internal scale. |
| precision/precision_loss.rs | Detect loss at conversion or interchange boundary. |
| precision/canonical_amount.rs | Delegate generic decimal encoding to Common and ledger field rules to canonicalisation. |
| precision/validation.rs | Compose precision checks. |
| rounding/mod.rs | Rounding evidence contracts. |
| rounding/policy_reference.rs | Bind applicable external rounding policy. |
| rounding/rounding_evidence.rs | Verify supplied rounding evidence; Common owns arithmetic. |
| rounding/residual_validation.rs | Require explicit residual assignment. |
| rounding/conservation.rs | Delegate to monetary/conservation.rs. |
| allocation/mod.rs | Allocation evidence contracts. |
| allocation/allocation_evidence.rs | Bind source amount and supplied allocations. |
| allocation/residuals.rs | Verify explicit residual treatment. |
| allocation/verification.rs | Verify sum of allocations equals source exactly. |

No f32/f64 in target financial interfaces, arithmetic or outputs. Use arbitrary-precision Common Money, exact decimal strings, explicit rounding policies and configurable resource budgets. No universal two-, six- or ten-place internal scale, tolerance, silent truncation, overflow or invalid-to-zero substitution. Currency display is external. Support historical, current and future currency identities including non-ISO and redenominated currencies; currency registry and subdivision definitions belong to Common/Currency. Nondecimal subdivision ratios may use exact rational metadata; amounts not exactly representable in decimal require an explicit approved representation or rounding policy, never silent approximation.

The existing six-decimal interchange contract remains authoritative until formally amended and versioned. Legacy ten-decimal float validation must be retired through consumer migration. A value such as 0.000000000001 must never silently become zero; if the active wire version cannot represent it, reject explicitly or use an approved newer version. Historical committed bytes and meanings remain unchanged. Do not fabricate precision lost in historical data.

For allocation A = sum(a_i) exactly. Common owns allocation and rounding algorithms; Accounting selects applicable policy; Core verifies conservation and evidence. Tests cover very small and large values, different decimal scales representing equal values, malformed inputs, explicit boundary refusal, residual conservation, currency mismatch and resource exhaustion. All modules above depend only on approved kernel/Common contracts; facades delegate and contain no duplicate authoritative arithmetic.

### Original requirement preservation — section 14

Common remains the sole decimal, rounding and allocation arithmetic authority. Ledger-specific exact accumulation and conservation predicates must be reused by all validation paths. A representation conversion must report loss before any commitment; a rejected interchange value must not be replaced by zero. Preserve legacy verification separately from new posting eligibility.

## 15. Currency integrity

The kernel validates denomination bindings and conservation, not exchange-rate discovery, currency registration or accounting treatment. Preserve existing accounting exchange.rs, fx_balances.rs, fx_revaluation.rs and fx_settlement.rs responsibilities. ADR-012 governs the functional currency of each ledger. Transaction and reporting currencies are distinct; unrelated denominations cannot be summed as though identical. Bind rate provenance, effective date, policy revision and conversion results where applicable. Currency identities must support historical, present and future definitions without a fixed ISO enumeration or universal decimal scale.

| File under currency/ | Exclusive contract |
|---|---|
| mod.rs | Export currency integrity contracts. |
| reference.rs | Consume versioned Common currency identity; reject unresolved references. |
| denomination.rs | Bind amount to denomination and definition revision. |
| functional_currency.rs | Verify ledger functional currency against authoritative context. |
| transaction_currency.rs | Preserve original transaction denomination and amount. |
| reporting_currency.rs | Bind reporting denomination without treating presentation as posting. |
| amount_binding.rs | Verify exact amount and currency association. |
| conversion_evidence.rs | Bind supplied conversion result to source, rate and policy; delegate arithmetic to Common. |
| rate_reference.rs | Identify authoritative rate evidence, not fetch rates. |
| rate_version.rs | Reject missing or mismatched rate revision. |
| balance_constraints.rs | Invoke sole double-entry predicate on applicable functional amounts. |
| settlement_constraints.rs | Verify supplied settlement evidence against applicable denomination contract. |
| revaluation_constraints.rs | Verify references and conservation of externally prepared revaluation effects. |
| rounding_constraints.rs | Delegate to monetary rounding evidence checks. |
| verification.rs | Compose currency checks and report incomplete evidence explicitly. |

Acceptance: mixed currencies cannot accidentally balance; unknown or expired definitions are resolved using effective-date evidence, not defaults; historical redenomination does not alter committed records; explicit residuals conserve amounts. Banking owns approved rate records; Common Market Data owns observations; Accounting determines translation and recognition. No float conversion or duplicate FX engine.

### Original requirement preservation — section 15

Currency identity is not merely a display code. Bind the authoritative definition revision and effective date; preserve original and functional amounts separately. Reporting translation cannot mutate committed effects. Common/Currency owns definitions, Banking approved rates, Common Market Data observations and Accounting treatment. No kernel rate catalogue or FX engine.

## 16. Accounting dimensions

Dimensions may describe departments, projects, funds, programmes, branches, cost centres, grants, contracts and future user-defined classifications. Registries and business vocabulary remain external. No fixed maximum dimension count; explicit resource budgets protect validation. Preserve historical identities and schema revisions.

| File under dimensions/ | Exclusive contract |
|---|---|
| mod.rs | Export dimension contracts. |
| reference.rs | Typed reference to authoritative dimension definition. |
| assignment.rs | Bind dimension value to movement identity. |
| dimension_set.rs | Represent supplied assignments without silent deduplication. |
| schema_reference.rs | Identify applicable external schema. |
| version.rs | Bind schema revision to validation context. |
| scope.rs | Verify Book and organisation scope using foundation checks. |
| cardinality.rs | Verify supplied schema cardinality, not hardcoded limits. |
| required_dimensions.rs | Verify required assignments against authoritative evidence. |
| combination_constraints.rs | Verify supplied allowed combinations without owning classification policy. |
| canonical_order.rs | Delegate deterministic ordering to canonicalisation. |
| verification.rs | Compose checks and return typed violations. |

Acceptance: reject missing required dimensions, cross-scope references and ambiguous duplicates; preserve exact allocations and reversal dimension bindings; deterministic encoding under reordered input where schema defines unordered sets. Accounting owns dimension policy; Common Classification owns reusable classification vocabulary.

### Original requirement preservation — section 16

Dimension cardinality and permitted combinations are external schema facts, not kernel business rules. Preserve historical assignments even after a registry changes. Scope, canonical ordering and duplicate detection delegate to their existing canonical predicates.

## 17. Accounting policy constraints

Ledger Core is accounting-standard neutral. It verifies financial effects against explicit authoritative constraint evidence, not an independent recognition or measurement engine. IFRS, IFRS for SMEs, IPSAS, national GAAP, fund accounting, encumbrance accounting, management accounting, consolidation, Islamic accounting and cash/accrual accounting remain supported through external policy contracts. This does not itself establish regulatory compliance.

| File under accounting_constraints/ | Exclusive contract |
|---|---|
| mod.rs | Export policy evidence contracts. |
| policy_reference.rs | Identify applicable policy authority and record. |
| policy_version.rs | Bind immutable revision. |
| policy_snapshot.rs | Carry trusted policy facts and validity context. |
| effective_period.rs | Verify applicability to financial effective date. |
| constraint_set.rs | Represent approved typed constraints, not arbitrary executable policy. |
| evaluation.rs | Compose kernel predicates against supplied constraints; unknown kinds are unsupported. |
| evidence.rs | Bind policy decision to exact intent and context. |
| account_constraints.rs | Verify supplied account eligibility and scope evidence. |
| recognition_constraints.rs | Verify binding to external recognition decision. |
| classification_constraints.rs | Verify supplied classification evidence. |
| measurement_constraints.rs | Verify exact supplied amounts and measurement evidence. |
| basis_constraints.rs | Bind cash/accrual or other approved basis evidence. |
| fund_constraints.rs | Apply explicitly supplied fund conservation constraints. |
| commitment_constraints.rs | Verify encumbrance-effect evidence without managing commitments. |
| consolidation_constraints.rs | Verify supplied elimination and adjustment effects. |
| statistical_constraints.rs | Distinguish nonmonetary records from authoritative monetary postings. |
| verification.rs | Report applicable, missing, invalid or unsupported evidence. |

Acceptance: stale policy revisions and mismatched intent digests fail; absent evidence is indeterminate, never success. Accounting owns standards interpretation and account management; Application obtains trusted evidence. Statistical quantities use Common Units and cannot substitute for monetary balance.

### Original requirement preservation — section 17

A valid evidence binding does not prove the external accounting decision is correct. Report structural integrity and policy-evidence verification separately. Accounting owns recognition, measurement, classification, basis and consolidation decisions; unsupported constraint kinds refuse rather than execute arbitrary supplied rules.

## 18. Financial period constraints

Accounting manages periods and calendars; Core validates supplied period evidence. Database atomically enforces relevant revisions at commit, including concurrent closure. ADR-013 continuous reporting does not require closing periods. Effective date and recording order remain distinct.

| File under period_constraints/ | Exclusive contract |
|---|---|
| mod.rs | Export period evidence contracts. |
| period_reference.rs | Identify applicable period. |
| period_snapshot.rs | Carry authoritative state and revision. |
| calendar_reference.rs | Bind external calendar definition. |
| effective_date.rs | Verify date applicability using Common temporal primitives. |
| open_period.rs | Verify evidence permitting ordinary posting. |
| closed_period.rs | Reject ordinary posting where policy forbids it. |
| adjustment_period.rs | Verify explicit adjustment permission. |
| backdating.rs | Bind approved effective date without changing commit sequence. |
| reopening_evidence.rs | Verify authorised reopening evidence and revision. |
| closing_preconditions.rs | Emit required state preconditions, not execute closure. |
| concurrent_closure.rs | Delegate revision conflict checks to concurrency contracts. |
| verification.rs | Compose period checks. |

Acceptance: closure between preparation and commit causes conflict or authorised revalidation; missing snapshot fails closed; historical reports remain reproducible without mandatory period closure. No period scheduler or calendar engine.

### Original requirement preservation — section 18

Period management and reopening authorisation remain Accounting and Application responsibilities. Bind the exact period revision and effective date to the intent; Database must atomically compare the revision at commitment. A reporting cutoff is not a posting closure.

## 19. Balance integrity

For an applicable account, closing balance = opening balance + sum of signed committed movements. Normal-balance convention comes from the authoritative financial model. Derived balances, cached views and reports are not independent financial truth. No universal prohibition on negative account balances. Ledger Services owns operational projections and reconciliation under ADR-002/009; Core owns pure integrity predicates.

| File under balance_integrity/ | Exclusive contract |
|---|---|
| mod.rs | Export pure balance verification contracts. |
| balance_reference.rs | Bind account, denomination, scope and history boundary. |
| movement.rs | Interpret signed effect from authoritative movement model. |
| exact_delta.rs | Use sole exact monetary accumulation for movement delta. |
| opening_balance.rs | Verify supplied opening evidence against history boundary. |
| closing_balance.rs | Verify supplied closing value equals opening plus delta. |
| running_balance.rs | Verify supplied sequence of balances incrementally; no projection store. |
| conservation.rs | Delegate to monetary conservation predicate. |
| control_totals.rs | Verify supplied control totals, not compute business reconciliation reports. |
| trial_balance_constraints.rs | Verify exact applicable debit/credit totals. |
| projection_contract.rs | Specify evidence needed to verify derived views. |
| snapshot_contract.rs | Bind snapshot to ledger head and version. |
| discrepancy.rs | Describe exact mismatch and affected evidence. |
| verification.rs | Compose pure balance checks. |

Acceptance: replay and supplied projections agree exactly; stale or incomplete history cannot certify current balances; unrelated currencies remain separate; no duplicate balance database or arithmetic engine.

### Original requirement preservation — section 19

Verify the identity closing = opening + signed movements only over a complete, scoped, denomination-consistent history. Normal-balance conventions are supplied facts. Ledger-services owns projections and reconciliation; the kernel checks supplied evidence without a second balance store or independent reporting engine.

## 20. Corrections, reversals and adjustments

Original journals remain immutable. Full reversal negates each original movement with exact multiplicity, account, currency, scope and applicable dimensions. For example debit Expense 500 and credit Bank 500 is reversed by credit Expense 500 and debit Bank 500; both records remain in history. Aggregate equivalence alone does not establish exact reversal. Existing one-full-reversal uniqueness must be enforced atomically by persistence. Partial reversal is a conditional extension, not authority to bypass existing uniqueness: requires explicit approved policy and compatible contract amendment, with cumulative eligibility checked atomically. Otherwise use authorised adjustment workflows.

| File under corrections/ | Exclusive contract |
|---|---|
| mod.rs | Export correction contracts. |
| correction_reference.rs | Identify correction and original commitment. |
| reason.rs | Bind supplied reason reference without interpreting business policy. |
| original_binding.rs | Verify immutable original identity and digest. |
| reversal/mod.rs | Export exact reversal predicates. |
| reversal/exact_match.rs | Single authoritative multiset comparison using exact Money. |
| reversal/line_multiplicity.rs | Preserve duplicate counts in matching; no aggregate-only equivalence. |
| reversal/account_binding.rs | Verify matching account references. |
| reversal/currency_binding.rs | Verify original denomination and exact amount bindings. |
| reversal/dimension_binding.rs | Verify applicable dimension identity and revision. |
| reversal/full_reversal.rs | Compose complete mirrored movement checks and uniqueness precondition. |
| reversal/partial_reversal.rs | Conditional approved extension; verify eligible residual and cumulative limits, otherwise unsupported. |
| reversal/verification.rs | Compose exact reversal evidence checks. |
| adjustment/mod.rs | Export adjustment contracts. |
| adjustment/effect.rs | Validate supplied new effects via normal posting rules. |
| adjustment/linkage.rs | Bind original and adjustment identities. |
| adjustment/constraints.rs | Verify external adjustment policy evidence. |
| adjustment/verification.rs | Compose adjustment checks. |
| reclassification/mod.rs | Export reclassification contracts. |
| reclassification/source.rs | Bind supplied source movement evidence. |
| reclassification/destination.rs | Bind destination account and scope evidence. |
| reclassification/conservation.rs | Delegate exact conservation checks. |
| reclassification/verification.rs | Compose reclassification checks. |
| restatement/mod.rs | Export restatement evidence contracts. |
| restatement/historical_binding.rs | Bind historical records without mutation. |
| restatement/policy_revision.rs | Bind externally authorised revised policy. |
| restatement/correction_chain.rs | Verify linked correction continuity. |
| restatement/verification.rs | Compose restatement evidence checks. |

Acceptance: reject wrong amount, currency, account, dimension, duplicate multiplicity, original identity or scope; concurrent duplicate reversal cannot both commit; corrections preserve original bytes; unsupported partial reversal refuses explicitly. Accounting determines treatment, Database enforces durable uniqueness, existing reversal.rs delegates to this single implementation.

### Original requirement preservation — section 20

Preserve exact movement multiplicity and original identity, not merely aggregate net equality. Accounting selects correction treatment; Database enforces atomic uniqueness. Partial reversals remain unsupported until approved policy and compatible persistence contracts exist. Never alter the original committed record.

## 51. Formal mathematical foundations

Normative extension to sections 7–22. These contracts refine existing predicates; they do not authorize a second validator. Let J be a finite ordered collection of lines, S a Book/ledger authority scope, C its versioned functional currency, and M the exact Common Money value domain. For each conventional monetary line l, debit(l), credit(l) are nonnegative and exactly one is positive. For every independently balanced posting group g, sum(debit(l)) = sum(credit(l)) over g in C. Equality is exact, not tolerance-based. Original transaction currencies are separately identified; unrelated currency values must never be summed to establish balance. Statistical quantities are separately typed. Zero-value metadata is not a monetary movement. No universal positive account-balance rule is imposed.

Define delta(a,J) as the exact sum of debit minus credit for account a under its stable identity. For a complete verified history H and trusted opening state B0, B(a,H)=B0(a)+sum(delta(a,J) for J in H). This is a verification relation, not a second production balance store. Reversal R of J must match the multiset of canonical line identities and financial attributes with debit and credit exchanged, preserving multiplicity; aggregate equality alone is insufficient. For allocations, sum(parts)+explicit residual=original, with any residual disposition authorized by policy. No implicit rounding is allowed.

Define transition Commit(H,J,e) only when the authoritative context, scope, exact predicate, expected predecessor, operation identity and commit evidence e satisfy sections 12–30. H' = H concatenated with J; every prior record is byte-identical under its historical commitment version. A rejected operation has no committed financial effects. Unknown outcome is not rejection. A retry of an already committed identical operation returns its original receipt, not H concatenated with J again. These relations are independent of execution order, storage engine and device. Common owns arithmetic; Accounting owns recognition; database owns durable transition execution.

## 59. Advanced monetary representation contracts

Common Money remains the sole authoritative monetary value type. Exact decimal strings are the interchange target; arbitrary supported precision and magnitude are not a promise of infinite memory. Historical, current, future, custom and redenominated currencies require stable versioned identity, subdivision and effective-date evidence from Common Currency. Non-decimal subdivisions may require exact rational conversion evidence; a non-terminating rational must not be silently coerced into Money. Reject or obtain explicit authorized rounding/residual treatment before posting. No float inputs or outputs in target authoritative APIs; legacy float paths isolated and retired under compatibility governance. Test huge coefficients, tiny scales, trailing zeros, signed zero, malformed exponent, unknown currency, redenomination and residual conservation. Existing six-decimal wire contract remains binding pending approved amendment; internal arithmetic is not capped by that boundary. Never silently accept an incompatible wire amount.

## Acceptance and evidence

Apply the acceptance criteria in the retained sections and the parent sections 88.11–88.18. Record canonical path, test revision, exact input, expected and observed outcome, evidence artifact and reviewer. No test or proof execution is claimed by this document.

## Revision history

- Initial supporting design: derived from Semantic Review 4 and the frozen 300-finding master reconciliation. Open source-level qualification remains binding.

## Individual qualification — batch 2

These proposed obligations refine the retained requirements. They do not create a second implementation authority. Acceptance scenarios are mandatory future evidence, not executed tests.

### MF-Q01 — Exact decimal domain

**Parent invariants:** LC-002, LC-003, LC-009.

**Normative obligation:** Model finite decimal value as integer coefficient times ten to a signed integer exponent, implemented exclusively through Common Money. Equality is exact numeric equality; encoding is profile-specific.

**Acceptance scenario:** Compare 1.00 and 1 exactly; distinguish representation rules without floating conversion.

**Evidence:** record canonical owner, revision, input and observed result; status pending.

### MF-Q02 — Currency-indexed conservation

**Parent invariants:** LC-001, LC-016, LC-017.

**Normative obligation:** For each required balancing group and currency identity, sum exact debit minus credit equals zero. Cross-currency amounts are not directly added; approved functional-currency effects must balance independently.

**Acceptance scenario:** Equal numeric amounts in unrelated currencies cannot establish balance.

**Evidence:** record canonical owner, revision, input and observed result; status pending.

### MF-Q03 — Allocation residual

**Parent invariants:** LC-004, LC-018.

**Normative obligation:** For input A and allocated amounts a_i, require sum(a_i)+r=A exactly. Residual r must be explicitly assigned or refused according to authorized policy; no hidden tolerance.

**Acceptance scenario:** Allocate 1 across three recipients at two decimals; 0.33 each without residual fails.

**Evidence:** record canonical owner, revision, input and observed result; status pending.

### MF-Q04 — Reversal multiset

**Parent invariants:** LC-014, LC-015.

**Normative obligation:** For each original movement tuple including account, scope, currency and exact amounts, reversal multiplicity equals multiplicity of its debit-credit-swapped tuple under the approved reversal profile.

**Acceptance scenario:** Two equal original lines cannot be replaced by one doubled reversal line.

**Evidence:** record canonical owner, revision, input and observed result; status pending.

### MF-Q05 — Rational conversion

**Parent invariants:** LC-003, LC-004.

**Normative obligation:** Represent nonterminating intermediate ratios through approved exact rational primitives or explicit approximation contracts outside authoritative Money; quantisation requires policy, residual and provenance.

**Acceptance scenario:** One third cannot be silently stored as an exact finite decimal.

**Evidence:** record canonical owner, revision, input and observed result; status pending.

### MF-Q06 — Partition equivalence

**Parent invariants:** LC-035, LC-036, LC-044.

**Normative obligation:** For disjoint complete partitions, exact reduction equals sequential reduction; budget consumption is cumulative and exhaustion yields incomplete, not partial success.

**Acceptance scenario:** Vary chunk order and size; exact totals agree or explicitly refuse under budget.

**Evidence:** record canonical owner, revision, input and observed result; status pending.

## Cross-document consistency qualification — pass 1

The controlling physical inventory is LEDGER-DESIGN.md sections 88.14–88.18 and 88.23. Earlier paths are historical requirement references, not instructions to create additional files. Resolve the following aliases before assigning implementation or verification work. All original obligations remain binding.

No explicit reference to the 32 reconciled source aliases was detected in this document by literal path matching.

The parent design controls ownership; approved ADRs control compatibility. This review does not certify semantic equivalence or executed conformance.

## Cross-document consistency qualification — pass 2

Apply the controlling interpretations in LEDGER-DESIGN.md section 88.24, including protected absence before retry, current authorization for receipt disclosure, observational verification and external activation authority. The following minimum evidence dependencies supplement, not replace, the local acceptance scenarios. Historical test references resolve through the canonical inventory. Execution remains pending.

| Local obligation | Parent LC dependencies | Minimum verification targets |
|---|---|---|
| MF-Q01 | LC-002, LC-003, LC-009 | `tests/exact_money.rs` |
| MF-Q02 | LC-001, LC-016, LC-017 | `tests/currency_integrity.rs`, `tests/double_entry.rs` |
| MF-Q03 | LC-004, LC-018 | `tests/allocation_conservation.rs`, `tests/exact_money.rs` |
| MF-Q04 | LC-014, LC-015 | `tests/exact_reversals.rs` |
| MF-Q05 | LC-003, LC-004 | `tests/exact_money.rs` |
| MF-Q06 | LC-035, LC-036, LC-044 | `tests/deterministic_execution.rs`, `tests/resource_exhaustion.rs` |


## Comprehensive semantic consistency — section 88.39

These controlling interpretations refine existing obligations; no prior requirement is removed. Acceptance remains pending execution.

- **SC-01:** Common Money is arbitrary precision; six decimal places constrain the active interchange profile only. Legacy ten-place float behavior is historical, not new posting authority. Acceptance: Reject nonzero seventh fractional digit at old wire boundary; preserve exact internal value and historical bytes.
- **SC-02:** Currency identity includes version and denomination; exact rational subdivision metadata does not authorize a second Money representation. Nonterminating decimal conversion requires explicit approved policy. Acceptance: A redenomination or one-third subdivision cannot silently change committed amount or currency.
- **SC-03:** Allocation residual is an explicit conserved component, not an unrecorded tolerance. If posted, it must be included exactly once in the complete effect set. Acceptance: Reject allocations whose rounded parts plus authorized residual do not equal the original.
- **SC-04:** Full reversal matches original line multiset with exchanged sides and atomic uniqueness. Partial reversal remains conditional; compensation is a new authorized operation. Acceptance: Two concurrent full reversals cannot both commit; aggregated lines cannot substitute for exact multiplicity.


## Interface and ownership consistency — section 88.40

Controlling design interpretations; executable acceptance pending.

- **SC-14 — Shared type ownership:** Common owns Money, shared identifiers and primitive versions; Core owns ledger-specific semantic wrappers and predicates. Wrappers preserve exact values and do not introduce independent monetary arithmetic or identity generation. Acceptance: Round-trip a large exact amount and typed identifier through Core without conversion to float or a second monetary representation. (Main design: 14; 41; 44; XO-01.)


## Physical responsibility uniqueness — section 88.41

- **SC-28:** `transaction/effect.rs` / `posting/effect.rs`. Consolidate delegation-only path. Transaction envelope references the canonical exact financial effect; no second effect type or arithmetic. Acceptance (pending): A substituted effect cannot pass transaction binding; exact amount survives without conversion.
- **SC-33:** `resource_management/streaming_budget.rs` / `resource_management/consumption.rs`. Retain streaming composition candidate: cumulative accounting across chunks uses one consumption mechanism; no separate resettable budget. Acceptance (pending): Split identical work into chunks; total consumption and exhaustion semantics remain equivalent.


## Monetary and distributed responsibility uniqueness — section 88.42

- **SC-39:** `src/monetary/rounding/conservation.rs` / `src/monetary/conservation.rs`. Consolidate delegation-only path; rounding evidence retains policy and residual binding, but exact conservation is checked by the canonical predicate. Acceptance (pending): A residual omitted from rounded allocations fails exact conservation.


## Portable, recovery and integrity ownership — section 88.43

- **SC-59:** `src/performance/streaming_commitments.rs` / `src/integrity/hash_chains/verification.rs`. Retain conditional. Streaming composition must preserve versioned ordering and cumulative resource budget; no alternative hash predicate. Acceptance (pending): Chunk boundary changes cannot change verification result for identical ordered history.


## Canonical inventory baseline — section 88.44

Resolve physical references through the 46 terminal aliases and 617-path register in LEDGER-DESIGN.md §88.44. All existing obligations remain binding at canonical destinations. This document does not authorize separate delegation-only files, new compatibility facades, or source-level readiness claims. Distinct composition, module exports, test coverage and dependency order remain subject to qualification.


## Module hierarchy qualification — section 88.45

Apply MH-01–MH-06 in LEDGER-DESIGN.md §88.45 to this specification. Resolve historical aliases before assigning implementation ownership. Candidate module paths do not authorize public exports or bypasses of validated types. Source declarations, consumer compatibility and executable coverage remain unverified.


## Implementation prerequisite alignment (88.46)

G0 Common primitives and G1 exact monetary semantics precede financial evaluation; G6 optimization must match reference semantics. This is a proposed qualification prerequisite, not a verified import graph. Existing obligations remain binding.


## G0/G1 prerequisite qualification (main design 88.47)

Apply the canonical prerequisite register to this specification. Common owns exact monetary primitives; ledger vocabulary binds scope, currency, version and evidence without a competing representation. Resource budgets are cumulative; diagnostics cannot determine financial success. Historical currency and effective/recorded time must remain distinct. Verify this document’s applicable predicates against their existing acceptance obligations before dependent gates qualify. The register is a proposed semantic dependency subset, not a verified import graph. No new path or public export is approved by this update.


## G2 financial predicate prerequisites (main design 88.48)

Apply the G2 register to the applicable obligations in this document. Reuse exact Common monetary primitives and canonical scope, double-entry and conservation predicates. Corrections preserve original history and full reversal uniqueness; partial reversal remains unapproved. Period evidence is revision-bound and atomic enforcement belongs to persistence, not pure validation. Unsupported policy evidence must not be represented as verified. Qualification requires negative cases for mismatched scope, amounts, multiplicity and stale revisions. The proposed semantic prerequisites do not establish actual imports or executable conformance.


## G3 canonical evidence prerequisites (main design 88.49)

Apply the G3 register to applicable obligations in this document. Preserve versioned canonical bytes and exact decimal amounts; bind cryptographic evidence to scope, lineage and algorithm version. Trusted checkpoints require independently established trust; inclusion does not establish completeness. Security evidence must bind the actor, operation, policy revision and freshness without duplicating external authorization or key custody. Reject unsupported algorithms, substituted evidence and incomplete verification. Conditional privacy proof providers require approved capabilities. Proposed prerequisites do not establish executable conformance.


## G4 posting and atomic commitment prerequisites (main design 88.50)

Apply the G4 register to applicable obligations in this document. Pure validation and commitment planning must not claim persistence. Bind exact effects, scope, operation identity, payload and expected revisions to the plan; Database must enforce atomic preconditions and return durable evidence. Reject partial effects, stale revisions, conflicting reuse and fabricated receipts. Resolve uncertain outcomes before retry. Preserve exact decimal amounts and immutable history. Proposed prerequisites do not establish executable conformance.


## G5 distributed processing and recovery prerequisites (main design 88.51)

Apply the G5 register to applicable obligations in this document. Bind evidence to ledger lineage, scope, operation, authority and historical version. Provisional effects and partial cross-ledger outcomes are not final commitments. Reject stale fencing, incomplete replication, lossy conversion and unsupported versions. Reconciliation does not post; recovery must preserve acknowledged effects and verify replay equivalence before activation. General recovery verification remains distinct from activation. External components execute replication, persistence and restoration. Proposed prerequisites do not establish executable conformance.


## G6/G7 verification and public integration prerequisites (main design 88.52)

Apply the canonical prerequisite register to applicable obligations in this document. Full and incremental results must agree on exact financial effects, coverage and canonical evidence; vary partitions and chunk boundaries, invalidate stale context and preserve cumulative budgets. Independent verification requires independently trusted inputs and explicit completeness and assurance. Legacy facades delegate to canonical predicates and cannot authorize lossy posting. Public export and consumer migration qualification remain pending; no new public API is approved by this register.


## Qualification artifact alignment (88.53)

Use independent exact arithmetic oracles and conservation checks. All 70 G8 artifact contracts are registered in the main design; no executable evidence is claimed. Existing obligations remain binding.


## Public API boundary qualification (main design §88.54)

No new numeric representation or approximate authoritative API. All PE-01–PE-12 rules apply; proposed visibility does not certify actual Rust exports. Preserve earlier obligations and require source-level qualification before release.


## Protected public contract qualification (main design §88.55)

Conversions must preserve exact values and explicit precision rules. PT-01–PT-08 apply in addition to earlier obligations. Actual symbol enforcement remains unverified.


## Legacy interface migration qualification (main design §88.56)

Golden expected values must be independent and exact. LM-01–LM-08 supplement earlier requirements; executable qualification remains pending.


## Physical inventory qualification (main design §88.57)

Require independent exact expected values for qualification artifacts. All PI-01–PI-08 gates apply; actual physical approval and executable evidence remain pending.


## Dependency-derived implementation sequencing (main design §88.58)

Establish independent exact oracles before optimization. The semantic waves are planning aids only; actual dependencies, external approvals and applicable G0–G8 qualification gates remain mandatory. Tests accompany implementation; failed checks block promotion.


## Final cross-document consistency (main design §88.59)

Apply CC-01–CC-12 as controlling interpretations of retained historical proposals. This document has 11 distinct explicit Rust/JSON path references: 10 canonical and 1 historical aliases; none unresolved under the stated audit scope. Historical alias references do not authorize duplicate files. All applicable earlier obligations remain binding at their canonical destinations. Structural agreement does not establish executable conformance or D4 readiness.


## Final replacement candidate qualification (main design §88.60)

Apply FR-01–FR-12 and the controlling precedence in §88.60. This specification contributes independent exact arithmetic oracles to the release evidence. Retain all prior obligations and report missing or indeterminate evidence as pending, not passed. Record source revision, configuration, evidence digest and independent reviewer for applicable acceptance results. Owner approval of the documentation does not establish implementation or D4 readiness. No physical creation or incompatible contract change is authorized by this candidate.
