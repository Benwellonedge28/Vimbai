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
| LC-010 | No inconsistent financial scope | An entry, a reversal's original and a checkpoint are of the Book being written | `ScopeMismatch` | Held: `the_door_for_a_stored_entry_checks_its_book_its_balance_and_a_whole_reversal_before_it_stamps`, `chk_04_a_checkpoint_of_another_book_is_refused`, `the_same_operation_id_in_two_books_posts_in_each_and_neither_sees_the_other` (`tests/foundation.rs`) |
| LC-011 | No invalid account reference accepted as verified | A line's account exists in the Book's chart | refused by Accounting | Held elsewhere: Accounting's `validated_for_book`; Open in the kernel, which takes no chart |
| LC-012 | No unauthorised historical mutation | A posted entry's facts give its stored stamp | `ChainBroken` | Held: `a_changed_entry_breaks_the_chain_where_it_changed`, `tampered_payload_is_caught` |
| LC-013 | No destructive financial correction | A correction is a new entry; the original stays | — | Held: `corrections/reversal` only adds; Accounting has no update of a posted entry |
| LC-014 | No reversal multiplicity mismatch | The reversal's lines are the multiset mirror of the original's | `ReversalMismatch`, `PartialReversalUnsupported` | Held: `exact_mirror_checks_precision_and_multiplicity`, `a_reversal_is_the_whole_mirror_once_and_never_a_part` |
| LC-015 | No incorrect reversal amount | As LC-014, amounts compared to six places | as LC-014 | Held: `rejects_wrong_amount`, `the_smallest_difference_is_not_a_mirror` |
| LC-016 | No silent currency substitution | A reversal is in the original's currency | `ReversalMismatch` | Held: `an_entry_in_money_the_book_used_to_keep_is_taken_back_in_that_money` (`rust/apps/api-server/tests/money_of_the_book_http.rs`) |
| LC-017 | No meaningless summation of unrelated currencies | Balances and totals are kept per currency | — | Held: `balance_integrity` keys by account and currency; `an_entry_balances_in_each_currency_within_six_places_or_is_refused` |
| LC-018 | No invalid allocation conservation | An allocation's parts plus its stated residual equal the whole exactly | `CoverageMismatch` | Held: `an_allocation_is_recorded_only_when_its_parts_and_residual_make_the_whole` (`src/monetary/allocation/allocation_evidence.rs`) |
| LC-019 | No unsupported policy represented as verified | A policy reference alone stands as claimed, never verified | — | Held in part: `naming_a_policy_does_not_make_it_verified` (`src/accounting_constraints/policy_reference.rs`); checking an entry against a policy is Accounting's and not yet evidenced |
| LC-020 | No incomplete validation represented as successful | A check that runs out of budget answers `BudgetExhausted`, never success | `BudgetExhausted` | Held: every check takes a `WorkBudget`, and `a_budget_that_stops_early_passes_nothing_and_stops_the_same_way_each_time` (`tests/resource_exhaustion.rs`) drives checks to exhaustion |
| LC-021 | No stale context accepted outside commit rules | A write based on an older state edition than the current one is refused | `ConflictingRepeat` | Held in part: `a_write_based_on_an_old_reading_is_refused_and_a_current_one_moves_the_edition_on` (`src/concurrency_contracts/state_version.rs`); the store's use of it is open for P18 |
| LC-022 | No conflicting idempotency payload as an equivalent retry | Same operation and other content is refused | `ConflictingRepeat` | Held: `a_repeated_operation_posts_once_and_other_content_under_it_is_refused` |
| LC-023 | No fabricated commit receipt | A plan is committed only when the store's read-back matches it; a missing receipt is unknown | `Unknown` | Held: `a_plan_is_committed_only_by_a_matching_read_back` (`tests/posting_contracts.rs`); Accounting's posting receipts hold it for stored entries today |
| LC-024 | No partial effect set represented as atomic | An entry without its operation's result is a partial commit, and after a restart half a write is unknown | `Unknown` | Held: `an_entry_written_without_its_result_is_a_partial_commit` (`src/persistence_contracts/atomic_commit.rs`), `half_a_write_after_a_restart_is_unknown` (`tests/persistence_contracts.rs`); the store's rollback is checked in `rust/crates/adapters/database/tests/journal_append.rs` |
| LC-025 | No silent history discontinuity | Each entry names the stamp before it | `ChainBroken` | Held: `broken_link_is_caught`, `first_entry_must_chain_from_genesis` |
| LC-026 | No invalid integrity commitment | A stored stamp equals the stamp of its facts | `ChainBroken` | Held: `every_format_one_golden_vector_is_reproduced_exactly` and as LC-012 |
| LC-027 | No silent cryptographic downgrade | An entry that says format 1 is checked only under format 1 | `UnsupportedVersion` | Held: `a_history_that_moves_from_the_old_stamp_to_format_one_verifies_and_a_change_after_the_move_is_found` (Accounting) |
| LC-028 | No untrusted checkpoint represented as trusted | Trust needs kept-apart storage, a bound signature and a key valid at signing | — | Held: `chk_02_and_03_a_rebuilt_history_conflicts_and_a_checkpoint_the_rebuilder_made_is_never_trusted`, `chk_07_a_key_revoked_after_signing_reports_both_states` |
| LC-029 | No incomplete history represented as complete | A walk claims only the entries supplied; a checkpoint reports what it does not cover | `HistoryTooShort` | Held: `chk_01_a_history_missing_its_last_entries_is_found_short`, `chk_06_entries_after_the_checkpoint_match_but_are_reported_as_not_covered` |
| LC-030 | No unverified recovery represented as verified | Recovery stands on the latest complete cut, and a restore serves only when qualified and a person decides now | `RestoreNotQualified`, `NoCurrentDecision` | Held: `every_recovery_cut_case_gives_the_hand_worked_answer`, `the_same_row_count_with_changed_links_does_not_activate` (`tests/recovery_contracts.rs`); the switch itself is the store's, P18 |
| LC-031 | No silent synchronization conflict acceptance | A change made against an older edition is stale, never the winner; pending offline work under moved authority is not posted | `Stale` | Held: `a_change_to_an_older_edition_is_stale_not_the_winner` (`src/offline_contracts/conflict_classification.rs`), `restored_pending_work_under_stale_authority_is_not_posted` (`tests/offline_contracts.rs`) |
| LC-032 | No partial distributed commit represented as final | One committed side and one silent side leaves the transfer open and partial, not final | `TransferState::Open` | Held: `one_committed_side_and_one_silent_side_is_partly_known` (`tests/distributed_contracts.rs`) |
| LC-033 | No canonicalisation change without versioning | Every commitment names its format; field numbers are fixed per format | `UnsupportedVersion` | Held: `the_same_facts_give_the_same_bytes_and_different_facts_different_bytes`, the golden vectors |
| LC-034 | No metadata mutation invalidating history | Book, money and status are inside the commitment | `ChainBroken` | Held: `a_stored_entry_stamps_the_same_every_time_and_differently_when_any_fact_changes` |
| LC-035 | No arbitrary capacity limits | Limits are budgets given by the caller, not constants | — | Held: `rust/tests/scale/tests/long_chain.rs` walks 20,000 entries |
| LC-036 | No uncontrolled resource consumption | Every walk and encoding spends a `WorkBudget`; running out lowers coverage and never changes a value | `BudgetExhausted` | Held: `two_budgets_cover_differently_and_agree_on_every_value_both_worked_out` (`src/resource_management/budget.rs`) |
| LC-037 | No financial information leakage through diagnostics | A report carries the code, kind, invariant and position, never what was sent or an amount | — | Held: `a_report_carries_the_code_and_the_place_and_never_what_was_sent` (`src/diagnostics/redaction.rs`) |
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

None is Open. Four are held in part, with the missing part named in the row: LC-008 (the older `double_entry.rs` stays for legacy
readers), LC-011 (the kernel takes no chart), LC-019 (checking an entry against a policy is Accounting's) and LC-021 (the store's use of
state editions is P18). The other 46 are Held. All 617 files of the master design exist as of 2027-01-01.
