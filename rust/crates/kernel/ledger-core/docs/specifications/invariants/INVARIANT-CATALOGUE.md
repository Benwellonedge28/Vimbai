# Vimbai Ledger Core — Invariant Catalogue

## As built, 2027-01-01

This section states what the code and tests show today. The design below it is kept as written.

The one index of the ledger's mandatory invariants, LC-001 to LC-050, with their original identifiers and wording (section 37 of
[RECONCILED-REQUIREMENTS.md](../../../RECONCILED-REQUIREMENTS.md)). Tests and other crates cite these identifiers rather than state a rule of
their own. Each row says what the rule means in quantified form, what is refused when it fails, and where it is shown to hold today.

Status words: **Held** means a test in this crate or a named suite shows the rule holding and failing. **Held elsewhere** means the owning
component enforces it and its test is named. **Open** means nothing yet shows it, and the row says what is missing. Paths are relative to
`rust/crates/kernel/ledger-core/` unless they start with `rust/`.

As of 2027-01-01.

| Id | Invariant | Predicate | Refusal | Status and evidence |
| --- | --- | --- | --- | --- |
| LC-001 | No unbalanced authoritative monetary journal | For every posted entry and every currency c, Σ debit(c) = Σ credit(c) exactly | `Unbalanced { currency }` | Held: `an_entry_balances_in_each_currency_within_six_places_or_is_refused` (`src/tests.rs`), `the_ledger_checks_a_stored_entry_before_it_is_stamped`, `rust/tests/financial-integrity/tests/posting_door.rs` |
| LC-002 | No floating-point authoritative monetary arithmetic | Every amount is Common `Money`; no `f32`/`f64` holds money | build refuses | Held: `cargo run -p xtask -- safety` checks figures for binary fractions; `Money` is the only amount type in `src/` |
| LC-003 | No silent monetary precision loss | An amount with a nonzero digit past six places is refused, never cut | `TooManyPlaces { line }` | Held: `a_seventh_place_is_refused_and_trailing_zeros_are_not` |
| LC-004 | No silent rounding | No operation in the kernel rounds an amount | as LC-003 | Held: as LC-003; no rounding function exists in `src/` outside `monetary/rounding`, which is not built |
| LC-005 | No negative debit or credit | ∀ line: debit ≥ 0 ∧ credit ≥ 0 | `NegativeAmount { line }` | Held: `rejects_an_amount_below_zero` |
| LC-006 | No line moving both sides | ∀ line: ¬(debit > 0 ∧ credit > 0) | `LineNotSingleSided { line }` | Held: `rejects_a_line_on_both_sides` |
| LC-007 | No invalid empty movement | An entry has ≥ 2 lines and each line moves > 0 | `TooFewLines`, `LineNotSingleSided` | Held: `rejects_a_single_line`, `rejects_a_line_that_moves_nothing` |
| LC-008 | No duplicate authoritative validation engine | Accounting's writer stamps only through `admit_stored` | — | Held: `rust/crates/domains/accounting/src/ledger_book.rs` calls `admit_stored`; the older `double_entry.rs` remains for legacy readers and is Open for removal |
| LC-009 | No competing monetary representation | Amounts are `Money`; the written form is six-place text | — | Held: as LC-002 |
| LC-010 | No inconsistent financial scope | An entry, a reversal's original and a checkpoint are of the Book being written | `ScopeMismatch` | Held: `the_door_for_a_stored_entry_checks_its_book_its_balance_and_a_whole_reversal_before_it_stamps`, `chk_04_a_checkpoint_of_another_book_is_refused` |
| LC-011 | No invalid account reference accepted as verified | A line's account exists in the Book's chart | refused by Accounting | Held elsewhere: Accounting's `validated_for_book`; Open in the kernel, which takes no chart |
| LC-012 | No unauthorised historical mutation | A posted entry's facts give its stored stamp | `ChainBroken` | Held: `a_changed_entry_breaks_the_chain_where_it_changed`, `tampered_payload_is_caught` |
| LC-013 | No destructive financial correction | A correction is a new entry; the original stays | — | Held: `corrections/reversal` only adds; Accounting has no update of a posted entry |
| LC-014 | No reversal multiplicity mismatch | The reversal's lines are the multiset mirror of the original's | `ReversalMismatch`, `PartialReversalUnsupported` | Held: `exact_mirror_checks_precision_and_multiplicity`, `a_reversal_is_the_whole_mirror_once_and_never_a_part` |
| LC-015 | No incorrect reversal amount | As LC-014, amounts compared to six places | as LC-014 | Held: `rejects_wrong_amount`, `the_smallest_difference_is_not_a_mirror` |
| LC-016 | No silent currency substitution | A reversal is in the original's currency | `ReversalMismatch` | Held: `an_entry_in_money_the_book_used_to_keep_is_taken_back_in_that_money` (`rust/apps/api-server/tests/money_of_the_book_http.rs`) |
| LC-017 | No meaningless summation of unrelated currencies | Balances and totals are kept per currency | — | Held: `balance_integrity` keys by account and currency; `an_entry_balances_in_each_currency_within_six_places_or_is_refused` |
| LC-018 | No invalid allocation conservation | An allocation's parts sum to the whole | — | Open: `monetary/allocation` is not built |
| LC-019 | No unsupported policy represented as verified | A policy revision the kernel does not know is not accepted | — | Open: policy evidence is not built; entries carry a revision number only |
| LC-020 | No incomplete validation represented as successful | A check that runs out of budget answers `BudgetExhausted`, never success | `BudgetExhausted` | Held: every check takes a `WorkBudget`; Open: no test drives a check to exhaustion yet |
| LC-021 | No stale context accepted outside commit rules | — | — | Open: revision checks belong to `transaction/` contracts not yet built |
| LC-022 | No conflicting idempotency payload as an equivalent retry | Same operation and other content is refused | `ConflictingRepeat` | Held: `a_repeated_operation_posts_once_and_other_content_under_it_is_refused` |
| LC-023 | No fabricated commit receipt | — | — | Held elsewhere: Accounting's posting receipts; Open in the kernel |
| LC-024 | No partial effect set represented as atomic | — | — | Held elsewhere: the rollback checks in `rust/crates/adapters/database/tests/journal_append.rs`; Open in the kernel |
| LC-025 | No silent history discontinuity | Each entry names the stamp before it | `ChainBroken` | Held: `broken_link_is_caught`, `first_entry_must_chain_from_genesis` |
| LC-026 | No invalid integrity commitment | A stored stamp equals the stamp of its facts | `ChainBroken` | Held: `every_format_one_golden_vector_is_reproduced_exactly` and as LC-012 |
| LC-027 | No silent cryptographic downgrade | An entry that says format 1 is checked only under format 1 | `UnsupportedVersion` | Held: `a_history_that_moves_from_the_old_stamp_to_format_one_verifies_and_a_change_after_the_move_is_found` (Accounting) |
| LC-028 | No untrusted checkpoint represented as trusted | Trust needs kept-apart storage, a bound signature and a key valid at signing | — | Held: `chk_02_and_03_a_rebuilt_history_conflicts_and_a_checkpoint_the_rebuilder_made_is_never_trusted`, `chk_07_a_key_revoked_after_signing_reports_both_states` |
| LC-029 | No incomplete history represented as complete | A walk claims only the entries supplied; a checkpoint reports what it does not cover | `HistoryTooShort` | Held: `chk_01_a_history_missing_its_last_entries_is_found_short`, `chk_06_entries_after_the_checkpoint_match_but_are_reported_as_not_covered` |
| LC-030 | No unverified recovery represented as verified | — | — | Open: `recovery_contracts` is not built |
| LC-031 | No silent synchronization conflict acceptance | — | — | Open: `offline_contracts` is not built |
| LC-032 | No partial distributed commit represented as final | — | — | Open: `distributed_contracts` is not built |
| LC-033 | No canonicalisation change without versioning | Every commitment names its format; field numbers are fixed per format | `UnsupportedVersion` | Held: `the_same_facts_give_the_same_bytes_and_different_facts_different_bytes`, the golden vectors |
| LC-034 | No metadata mutation invalidating history | Book, money and status are inside the commitment | `ChainBroken` | Held: `a_stored_entry_stamps_the_same_every_time_and_differently_when_any_fact_changes` |
| LC-035 | No arbitrary capacity limits | Limits are budgets given by the caller, not constants | — | Held: `rust/tests/scale/tests/long_chain.rs` walks 20,000 entries |
| LC-036 | No uncontrolled resource consumption | Every walk and encoding spends a `WorkBudget` | `BudgetExhausted` | Held in code; Open: no exhaustion test yet |
| LC-037 | No financial information leakage through diagnostics | Errors name lines and currencies, never amounts | — | Held in code: `LedgerError` messages carry no amount; Open: no redaction test |
| LC-038 | No first-party unsafe Rust | `#![forbid(unsafe_code)]` at every root | build refuses | Held: `cargo run -p xtask -- safety` |
| LC-039 | No direct database dependency | `Cargo.toml` names no store | — | Held: the crate's dependencies are Common, serde_json and hex |
| LC-040 | No dependency on accounting domains | as LC-039 | — | Held: as LC-039 |
| LC-041 | No duplicate authentication engine | — | — | Held: the kernel has none |
| LC-042 | No duplicate synchronization engine | — | — | Held: the kernel has none |
| LC-043 | No competing source of financial truth | Only the kernel's door stamps a posted entry | — | Held: as LC-008 |
| LC-044 | No nondeterministic authoritative validation | The same facts give the same bytes and result | — | Held: `stamps_are_deterministic_and_key_order_insensitive`, the golden vectors |
| LC-045 | No mandatory internet dependency | — | — | Held: the kernel makes no calls |
| LC-046 | No central server for pure validation | — | — | Held: as LC-045 |
| LC-047 | No placeholder production implementation | Every built file does what its page says | — | Held for built files; the unbuilt ones are absent, not stubbed |
| LC-048 | No unapproved dependency exception | — | — | Held: no exception is in use |
| LC-049 | No incompatible migration without verification | A history that moves formats verifies as one | `ChainBroken` | Held: as LC-027 |
| LC-050 | No unsupported production-readiness declaration | — | — | Held: [LEDGER-DESIGN.md](../../../LEDGER-DESIGN.md) says what is built and what is open |

### Counting

Six are Open: LC-018, LC-019, LC-021, LC-030, LC-031 and LC-032. Seven are held in part, with the missing part named in the row: LC-008,
LC-011, LC-020, LC-023, LC-024, LC-036 and LC-037. The other 37 are Held. Each Open part closes when its module is built in the waves of
section 88.58.

## The design

**Status:** proposed normative design; implementation and independent qualification pending.

**Authority:** `LEDGER-DESIGN.md`, sections 9, 37, 52; latest alias dispositions control physical paths.

## Purpose and scope

Index every LC and F invariant with quantified predicate, domain, refusal outcome and test reference; preserve original identifiers.

## Specific contract and counterexample

For every accepted operation, every applicable LC and F predicate must succeed; missing evidence is incomplete, not true. For every rejected operation no authoritative effect may be published. The invariant catalogue below retains original identifiers and the individual LC test mapping. F predicates retain their original formal scope; additional test mapping requires review.

## Ownership and assumptions

Common owns exact primitives; ledger-core owns financial predicates and commitment semantics; Database owns durable execution; Application composes authoritative context. External policy, identity, transport and replication are not reimplemented here. Historical evidence is interpreted using its original approved profile.

## Detailed normative requirements

The following retained source sections provide the complete applicable parent requirements. Their original numbering is intentional for traceability; later parent reconciliation decisions take precedence over superseded physical paths.

## 9. Financial invariants

The original nested structure is retained. All predicates are pure; validation composes them and never duplicates their arithmetic.

| File under invariants/ | Contract |
|---|---|
| mod.rs | Export predicates. |
| catalogue.rs | Stable LC identifiers (retain LC-001–050). |
| invariant_id.rs | Typed invariant identifier. |
| evaluation.rs | Predicate result vocabulary. |
| violations.rs | Structured violation evidence. |
| composition.rs | Deterministic composition, not a second validation engine. |
| double_entry/mod.rs | Expose exact double-entry predicates. |
| double_entry/balance.rs | Compare exact totals for equality, no tolerance. |
| double_entry/line_structure.rs | Exactly one positive side per conventional monetary line. |
| double_entry/minimum_structure.rs | At least two monetary lines, an accounting invariant rather than capacity limit. |
| double_entry/non_negative.rs | Reject negative debit or credit. |
| double_entry/exact_totals.rs | Delegate to monetary/exact_totals.rs. |
| double_entry/compound_entries.rs | Apply the same predicates to arbitrary compound entries. |
| identity/mod.rs | Export identity predicates. |
| identity/journal_identity.rs | Validate journal identity and supplied uniqueness evidence. |
| identity/transaction_identity.rs | Delegate operation identity semantics to transaction/. |
| identity/line_identity.rs | Detect duplicate line identities. |
| identity/source_identity.rs | Validate source bindings under the applicable profile; do not assume one source means one journal. |
| scope/mod.rs | Export scope checks. |
| scope/book.rs | Enforce Book binding. |
| scope/organisation.rs | Enforce organisation binding. |
| scope/account.rs | Validate account scope evidence. |
| scope/cross_scope.rs | Reject cross-scope postings absent approved coordination contract. |
| history/mod.rs | Export history predicates. |
| history/immutability.rs | Reject destructive committed-record changes. |
| history/continuity.rs | Delegate chain continuity to integrity/. |
| history/uniqueness.rs | Define uniqueness requirements; Database enforces atomically. |
| history/correction_linkage.rs | Delegate correction matching to corrections/. |
| history/historical_consistency.rs | Verify versioned historical meaning. |
| conservation/mod.rs | Export conservation checks. |
| conservation/monetary.rs | Delegate to monetary/conservation.rs. |
| conservation/currency.rs | Delegate denomination checks to currency/. |
| conservation/quantity.rs | Check supplied like-unit conservation where applicable; no conversion engine. |
| conservation/batch.rs | Check declared batch conservation without hiding an invalid individual journal. |

For conventional monetary journals, sum(debits) = sum(credits) exactly. Each side is nonnegative and exactly one side per line is positive. Example: debit inventory 1000, debit recoverable tax 150, credit supplier payable 1150; both totals equal 1150. Balance alone proves neither authorisation nor economic legitimacy. Test one-sided, zero, negative, compound, tiny and large exact amounts; reject mixed denominations where no valid functional-currency context exists. No universal nonnegative account balance rule.

## 37. Mandatory ledger invariants

Preserve existing LC identifiers and meanings. The catalogue is the single authoritative index; tests and consumer contracts reference these identifiers rather than defining competing predicates.

| Identifier | Mandatory invariant |
|---|---|
| LC-001 | No unbalanced authoritative monetary journal |
| LC-002 | No floating-point authoritative monetary arithmetic |
| LC-003 | No silent monetary precision loss |
| LC-004 | No silent rounding |
| LC-005 | No negative debit or credit in the conventional posting model |
| LC-006 | No monetary line moving both sides |
| LC-007 | No invalid empty monetary movement |
| LC-008 | No duplicate authoritative validation engine |
| LC-009 | No competing monetary representation |
| LC-010 | No inconsistent financial scope |
| LC-011 | No invalid account reference accepted as verified |
| LC-012 | No unauthorised historical mutation |
| LC-013 | No destructive financial correction |
| LC-014 | No reversal multiplicity mismatch |
| LC-015 | No incorrect reversal amount |
| LC-016 | No silent currency substitution |
| LC-017 | No meaningless summation of unrelated currencies |
| LC-018 | No invalid allocation conservation |
| LC-019 | No unsupported financial policy represented as verified |
| LC-020 | No incomplete validation represented as successful |
| LC-021 | No stale financial context accepted outside commit rules |
| LC-022 | No conflicting idempotency payload treated as an equivalent retry |
| LC-023 | No fabricated commit receipt |
| LC-024 | No partial financial effect set represented as atomic |
| LC-025 | No silent history discontinuity |
| LC-026 | No invalid integrity commitment |
| LC-027 | No silent cryptographic downgrade |
| LC-028 | No untrusted checkpoint represented as independently trusted |
| LC-029 | No incomplete history represented as complete |
| LC-030 | No unverified recovery represented as verified |
| LC-031 | No silent synchronization conflict acceptance |
| LC-032 | No partial distributed commit represented as final |
| LC-033 | No historical canonicalization change without versioning |
| LC-034 | No financial metadata mutation invalidating historical meaning |
| LC-035 | No arbitrary architectural capacity limits |
| LC-036 | No uncontrolled resource consumption |
| LC-037 | No financial information leakage through diagnostics |
| LC-038 | No first-party unsafe Rust |
| LC-039 | No direct database dependency |
| LC-040 | No dependency on accounting domains |
| LC-041 | No duplicate authentication or authorization engine |
| LC-042 | No duplicate synchronization engine |
| LC-043 | No competing source of financial truth |
| LC-044 | No nondeterministic authoritative validation |
| LC-045 | No mandatory internet dependency |
| LC-046 | No mandatory central-server dependency for pure validation |
| LC-047 | No placeholder production implementation |
| LC-048 | No unapproved architectural dependency exception |
| LC-049 | No incompatible migration without verification |
| LC-050 | No unsupported production-readiness declaration |

### 37.1 Strengthened interpretations (no renumbering)

LC-002–004 and LC-009 prohibit float-based target monetary inputs, outputs and intermediate calculations, fixed internal monetary scale, invalid-to-zero fallback and implicit rounding. LC-014–015 require exact multiset reversal including currency, dimensions and original identity. LC-016–017 require versioned currency identity, never inference from amount or symbol. LC-021 and LC-023–024 require fresh commit preconditions and durable evidence before final receipt. LC-031–034 forbid silent merging of conflicting final offline histories or rewriting original commitments during migration. LC-008 and LC-043 require one authoritative predicate per financial invariant, with compatibility and verification facades delegating to it. LC-035–036 distinguish arbitrary business caps from explicit finite execution budgets. LC-050 requires evidence for each claimed readiness level.

### 37.2 Enforcement and evidence

| Invariants | Primary evidence and enforcement boundary |
|---|---|
| LC-001–009 | Core exact validation and Common Money conformance; legacy caller migration tests. |
| LC-010–011, 016–020 | Core scope and financial evidence checks; authoritative account, currency and policy providers. |
| LC-012–015 | Core correction predicates and Database append-only/uniqueness enforcement. |
| LC-021–024 | Core transaction contracts and Database atomic commit, isolation, durable idempotency and receipt tests. |
| LC-025–030, 033–034 | Versioned integrity vectors, trusted checkpoint and recovery/migration evidence. |
| LC-031–032 | Offline Sync and distributed coordinator conformance to Core authority/finality contracts. |
| LC-035–037 | Resource exhaustion, streaming equivalence and diagnostic redaction tests. |
| LC-038–043, 045–048 | Source, dependency, offline execution and architecture checks; no placeholders or duplicate authority. |
| LC-044 | Deterministic cross-platform golden vectors and property tests. |
| LC-049–050 | Migration equivalence, consumer conformance and documented readiness evidence. |

Each invariant must have a positive case, negative case and explicit incomplete-evidence case where applicable. External enforcement must be demonstrated in the owning component; pure kernel tests cannot prove actual database durability or security enforcement. The catalogue specifies requirements, not claims that existing implementation satisfies them.

**Original requirement preservation review (37).** LC-001 through LC-050 retain their original identifiers and normative wording. Strengthened interpretations and later identifiers supplement rather than replace them. Each applicable invariant requires a canonical owner, enforcement location and executable evidence; external enforcement obligations are not instructions to implement another crate inside Core.

## 52. Machine-verifiable financial invariants

Retain LC-001–050 unchanged. Each invariant shall have a stable predicate identifier, input domain, assumptions, expected result, counterexample fixture, implementation owner and test evidence. The following refinement identifiers supplement rather than renumber the catalogue.

| Refinement | Predicate and acceptance evidence | Parent |
|---|---|---|
| F-01 | Exact balance for every authorized monetary group; generated unbalanced groups fail | LC-001–007 |
| F-02 | No floating-point authoritative input, output or intermediate; dependency and call-path audit | LC-002,009 |
| F-03 | Append-only prefix preservation; mutation and deletion attempts fail | LC-012,013 |
| F-04 | Reversal bijection over line multiset and atomic uniqueness | LC-014,015 |
| F-05 | Same operation and intent yields same durable receipt; conflicting intent fails | LC-022–024 |
| F-06 | Stale context cannot commit; race schedules tested on both backends | LC-021 |
| F-07 | Verified history completeness requires trusted coverage evidence | LC-025–030 |
| F-08 | Equivalent canonical inputs produce identical bytes across supported targets | LC-033,044 |
| F-09 | No provisional or partial effect set masquerades as final | LC-031,032 |
| F-10 | Exhausted budget never produces successful verification | LC-020,035,036 |

Use property tests, bounded model checking and independent reference vectors. Model checking is evidence about the model, not proof of arbitrary Rust executions. Record model bounds, assumptions, tool versions, counterexamples and refinement mapping. No proof or test is claimed executed by this document.

## Acceptance and evidence

Apply the acceptance criteria in the retained sections and the parent sections 88.11–88.18. Record canonical path, test revision, exact input, expected and observed outcome, evidence artifact and reviewer. No test or proof execution is claimed by this document.

## Revision history

- Initial supporting design: derived from Semantic Review 4 and the frozen 300-finding master reconciliation. Open source-level qualification remains binding.

## Individual qualification — batch 2

These proposed obligations refine the retained requirements. They do not create a second implementation authority. Acceptance scenarios are mandatory future evidence, not executed tests.

### IC-Q01 — Applicability closure

**Parent invariants:** LC-019, LC-020.

**Normative obligation:** Derive applicable predicates from the versioned operation kind and authoritative context; an unknown kind or missing applicability evidence cannot become not-applicable. Record predicate identifier, profile, scope and outcome.

**Acceptance scenario:** Omit a required predicate from a balanced posting; validation must refuse rather than certify.

**Evidence:** record canonical owner, revision, input and observed result; status pending.

### IC-Q02 — Predicate composition

**Parent invariants:** LC-008, LC-043.

**Normative obligation:** Compose canonical predicate results with explicit dependency ordering; a successful dependent predicate cannot override a failed prerequisite. Distinguish failed, incomplete and genuinely inapplicable.

**Acceptance scenario:** Provide valid arithmetic with invalid account evidence; no validated intent is produced.

**Evidence:** record canonical owner, revision, input and observed result; status pending.

### IC-Q03 — Evidence binding

**Parent invariants:** LC-010, LC-021.

**Normative obligation:** Bind each successful predicate result to the exact intent, scope and protected dependency versions. Reuse only when all bindings remain equal.

**Acceptance scenario:** Reuse a result from another Book or changed policy version; reject.

**Evidence:** record canonical owner, revision, input and observed result; status pending.

### IC-Q04 — Historical applicability

**Parent invariants:** LC-033, LC-034.

**Normative obligation:** Resolve historical predicate profiles using original commitment evidence, not current defaults. Unsupported historical profile yields incomplete verification.

**Acceptance scenario:** Change current policy and verify an old entry; original interpretation remains unchanged.

**Evidence:** record canonical owner, revision, input and observed result; status pending.

### IC-Q05 — Coverage accounting

**Parent invariants:** LC-020, LC-029.

**Normative obligation:** Report required, evaluated, failed, incomplete and inapplicable predicate identifiers as disjoint outcome sets for the declared scope; require full coverage for success.

**Acceptance scenario:** Remove a history segment; completeness cannot pass even if all supplied entries balance.

**Evidence:** record canonical owner, revision, input and observed result; status pending.

### IC-Q06 — Invariant regression

**Parent invariants:** LC-047, LC-050.

**Normative obligation:** For each LC identifier retain positive and negative evidence, canonical owner and test revision; new predicates cannot renumber or weaken existing ones.

**Acceptance scenario:** Delete a negative case or owner mapping; qualification remains blocked.

**Evidence:** record canonical owner, revision, input and observed result; status pending.

## Cross-document consistency qualification — pass 1

The controlling physical inventory is LEDGER-DESIGN.md sections 88.14–88.18 and 88.23. Earlier paths are historical requirement references, not instructions to create additional files. Resolve the following aliases before assigning implementation or verification work. All original obligations remain binding.

No explicit reference to the 32 reconciled source aliases was detected in this document by literal path matching.

The parent design controls ownership; approved ADRs control compatibility. This review does not certify semantic equivalence or executed conformance.

## Cross-document consistency qualification — pass 2

Apply the controlling interpretations in LEDGER-DESIGN.md section 88.24, including protected absence before retry, current authorization for receipt disclosure, observational verification and external activation authority. The following minimum evidence dependencies supplement, not replace, the local acceptance scenarios. Historical test references resolve through the canonical inventory. Execution remains pending.

| Local obligation | Parent LC dependencies | Minimum verification targets |
|---|---|---|
| IC-Q01 | LC-019, LC-020 | `tests/accounting_constraints.rs`, `tests/resource_exhaustion.rs` |
| IC-Q02 | LC-008, LC-043 | `tests/regression_tests.rs` |
| IC-Q03 | LC-010, LC-021 | `tests/concurrency_contracts.rs`, `tests/foundation.rs` |
| IC-Q04 | LC-033, LC-034 | `tests/canonicalisation.rs`, `tests/temporal_integrity.rs` |
| IC-Q05 | LC-020, LC-029 | `tests/merkle_proofs.rs`, `tests/resource_exhaustion.rs` |
| IC-Q06 | LC-047, LC-050 | `tests/regression_tests.rs` |

## Cross-document consistency qualification — pass 3

Record each predicate separately in the evidence report; an inapplicable nonmonetary record must not be counted as a valid monetary line.

| Obligation | Parent invariant | Canonical predicate | Minimum test |
|---|---|---|---|
| JG-01 | LC-005 | `src/invariants/double_entry/non_negative.rs` | `tests/double_entry.rs` |
| JG-02 | LC-006 | `src/invariants/double_entry/line_structure.rs` | `tests/double_entry.rs` |
| JG-03 | LC-007 | `src/invariants/double_entry/line_structure.rs` | `tests/compound_journals.rs` |
| JG-04 | LC-011 | `src/invariants/scope/account.rs` | `tests/posting_contracts.rs` |

#### JG-01 — LC-005

For conventional debit/credit representation both exact amounts must be nonnegative. Reject a negative side even if net totals balance. A signed external movement must be explicitly normalized by its owning adapter before validation; never take absolute values silently.

Negative acceptance: Debit -1, credit 0; debit 0, credit -1; balanced journal containing negative lines: all refuse.

#### JG-02 — LC-006

Exactly one side of a monetary line must be strictly positive and the other exactly zero. Do not net two positive sides into one or accept them because the journal balances.

Negative acceptance: Debit 10 and credit 10 on one line refuses; separate debit and credit lines may pass this predicate only.

#### JG-03 — LC-007

A monetary line with both sides zero is invalid; an empty monetary journal cannot establish a financial posting. Nonmonetary metadata belongs outside monetary lines. Do not discard invalid lines to manufacture a successful validation.

Negative acceptance: Zero-only line among valid lines, empty journal, and decimal zero with trailing zeros refuse as monetary movements.

#### JG-04 — LC-011

Every monetary line requires authoritative account evidence bound to its identifier, book, applicable effective policy and protected dependency version. Missing, foreign or mismatched evidence cannot verify; stale evidence requires revalidation or refusal. Account creation and lifecycle remain external; approved provisional creation must be bound to the same atomic effect set.

Negative acceptance: Unknown account, same identifier in another book, stale account version and unbound provisional account all prevent verified commitment.

Execution evidence remains pending.


## Interface and ownership consistency — section 88.40

Controlling design interpretations; executable acceptance pending.

- **SC-14 — Shared type ownership:** Common owns Money, shared identifiers and primitive versions; Core owns ledger-specific semantic wrappers and predicates. Wrappers preserve exact values and do not introduce independent monetary arithmetic or identity generation. Acceptance: Round-trip a large exact amount and typed identifier through Core without conversion to float or a second monetary representation. (Main design: 14; 41; 44; XO-01.)
- **SC-23 — Verification interface:** Verification report distinguishes checked range, completeness, predicate results and independent trust. A valid partial proof or digest cannot imply full history coverage; read errors must propagate rather than terminate iteration as success. Acceptance: Inject a read failure between valid records; report incomplete or error, never complete verified history. (Main design: 34; 41.1; 64.)
- **SC-25 — Single implementation ownership:** Historical alias paths preserve obligations but are not additional physical implementations. Facades delegate to canonical predicates; independent test oracles are not production authorities. Acceptance: Architecture and call-path review finds two production balance or reversal predicates; qualification fails even if outputs agree on samples. (Main design: 87; 88.14–88.18; 85.)


## Physical responsibility uniqueness — section 88.41

- **SC-37:** `verification/scope_verifier.rs` / `invariants/scope/cross_scope.rs`. Retain scope composition across book, organisation, account and cross-scope predicates; never treat cross-scope check alone as complete. Acceptance (pending): Substituted account within otherwise valid organisation and book fails.
- **SC-38:** `verification/evidence_bundle_verifier.rs` / `verification/report.rs`. Retain orchestration candidate; report is result model, not independent verifier. Dispatch requested guarantees to canonical predicates and preserve incomplete results. Acceptance (pending): One successful proof cannot mask an unsupported requested guarantee.


## Monetary and distributed responsibility uniqueness — section 88.42

- **SC-40:** `src/monetary/sign.rs` / `src/invariants/double_entry/line_structure.rs`. Retain only as composition candidate if a monetary profile requires sign interpretation distinct from conventional debit/credit; conventional line structure and non_negative predicates remain authoritative. Acceptance (pending): A negative debit cannot become valid through an alternative sign interpretation.
- **SC-50:** `src/offline_contracts/replica_identity.rs` / `src/distributed_contracts/replica_reference.rs`. Consolidate delegation-only path; device identity and delegated authority remain distinct evidence from replica reference. Acceptance (pending): A valid replica reference alone cannot authorize posting.


## Portable, recovery and integrity ownership — section 88.43

- **SC-56:** `src/verification/scope_verifier.rs` / `src/invariants/scope/cross_scope.rs`. Consolidate. Dispatch requested scope checks to canonical book, organisation, account and cross-scope predicates; preserve coverage reporting at verification entry point. Acceptance (pending): Matching account identifier in a different Book fails.


## Canonical inventory baseline — section 88.44

Resolve physical references through the 46 terminal aliases and 617-path register in LEDGER-DESIGN.md §88.44. All existing obligations remain binding at canonical destinations. This document does not authorize separate delegation-only files, new compatibility facades, or source-level readiness claims. Distinct composition, module exports, test coverage and dependency order remain subject to qualification.


## Module hierarchy qualification — section 88.45

Apply MH-01–MH-06 in LEDGER-DESIGN.md §88.45 to this specification. Resolve historical aliases before assigning implementation ownership. Candidate module paths do not authorize public exports or bypasses of validated types. Source declarations, consumer compatibility and executable coverage remain unverified.


## Implementation prerequisite alignment (88.46)

G2 predicates remain canonical; G4 validation composes them and G6 verification reuses them. This is a proposed qualification prerequisite, not a verified import graph. Existing obligations remain binding.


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

Record invariant IDs for positive and negative tests. All 70 G8 artifact contracts are registered in the main design; no executable evidence is claimed. Existing obligations remain binding.


## Public API boundary qualification (main design §88.54)

Invariant predicates stay canonical; expose only reviewed compositions. All PE-01–PE-12 rules apply; proposed visibility does not certify actual Rust exports. Preserve earlier obligations and require source-level qualification before release.


## Protected public contract qualification (main design §88.55)

No public construction path may bypass applicable invariants. PT-01–PT-08 apply in addition to earlier obligations. Actual symbol enforcement remains unverified.


## Legacy interface migration qualification (main design §88.56)

Legacy checks cannot waive canonical invariants. LM-01–LM-08 supplement earlier requirements; executable qualification remains pending.


## Physical inventory qualification (main design §88.57)

Every merged or split predicate must retain its LC coverage and negative tests. All PI-01–PI-08 gates apply; actual physical approval and executable evidence remain pending.


## Dependency-derived implementation sequencing (main design §88.58)

Pair each predicate with independent negative tests. The semantic waves are planning aids only; actual dependencies, external approvals and applicable G0–G8 qualification gates remain mandatory. Tests accompany implementation; failed checks block promotion.


## Final cross-document consistency (main design §88.59)

Apply CC-01–CC-12 as controlling interpretations of retained historical proposals. This document has 19 distinct explicit Rust/JSON path references: 17 canonical and 2 historical aliases; none unresolved under the stated audit scope. Historical alias references do not authorize duplicate files. All applicable earlier obligations remain binding at their canonical destinations. Structural agreement does not establish executable conformance or D4 readiness.


## Final replacement candidate qualification (main design §88.60)

Apply FR-01–FR-12 and the controlling precedence in §88.60. This specification contributes invariant evidence and negative cases to the release evidence. Retain all prior obligations and report missing or indeterminate evidence as pending, not passed. Record source revision, configuration, evidence digest and independent reviewer for applicable acceptance results. Owner approval of the documentation does not establish implementation or D4 readiness. No physical creation or incompatible contract change is authorized by this candidate.
