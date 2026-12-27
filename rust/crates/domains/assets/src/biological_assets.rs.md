# biological_assets.rs design contract

## As built, 2026-12-27

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

Living animals and growing plants (IAS 41).

| Rule | Where it is tested |
| --- | --- |
| Worth the price less what selling costs | `a_herd_is_worth_its_price_less_what_selling_costs` |
| A price nobody sent is null and named, and then there is no total. A mature animal was worth 5,000 until 2026-12-27 | `a_price_nobody_sent_is_not_guessed` |
| Growth is profit, and is told from a change in price by the value of one | `growth_is_profit_and_is_told_from_the_price` |
| A harvest starts in the stock without the cost of selling | `a_harvest_starts_in_the_stock_without_the_cost_of_selling` |
| The three ways to find a value | `the_three_ways_to_find_a_value` |
| A figure that is needed is refused by name | `a_figure_that_was_not_sent_or_cannot_be_is_refused` |
| A plant that bears is written off (IAS 16), an animal is not | `a_plant_that_bears_is_written_off_and_an_animal_is_not` |
| How each value was found has to be sent | `how_each_value_was_found_has_to_be_sent` |
| Every digit is kept | `a_long_amount_keeps_every_digit` |

**Contract:** TRUST8-036 · **Owner lane:** Assets · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/assets/src/biological_assets.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Record scoped biological asset observation, quantity unit, valuation basis and date separately from Accounting recognition.

## Boundary and compatibility

Assets owns the scoped asset register and lifecycle observations; Accounting owns interpretation, and Ledger authority confirms postings. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

AssetValuationEvidenceMissing makes observations usable without qualified financial value. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST8-036-A1

Quantity observed but no approved equivalently measured valuation: no price imputed. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


---

## Candidate 108: source-anchored implementation readiness

# Ownership

This file owns the declarations and behavior scoped to this module in [`rust/crates/domains/assets/src/biological_assets.rs`](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/domains/assets/src/biological_assets.rs). Start at the pinned review anchor **fn zero**, line 25; an anchor is not a verified runtime effect.

# Does not own

This file does not own adjacent capabilities or a sibling crate’s authority. Use Safe Rust for implementation and native concurrency at the declared boundary.

# Invariants

Observed pinned source `rust/crates/domains/assets/src/biological_assets.rs:198` (`asset_id: "TBD".to_string(),`): The biological transformation breakdown substitutes TBD for every asset identity, so a row cannot identify a particular source asset.

Revision 58 source observation at 2187ba166dcc (blob c0fe659395cbdce45d20352efe9470eadd6818e4): Transformation and harvest are modeled as separate inputs.

Proposed qualified behavior: Record durable custody/harvest observation, measurement units, date, price source and transformation lineage; derived valuation isn't harvest completion or posting.

Revision 52 source observation at 2187ba166dcc (blob c0fe659395cbdce45d20352efe9470eadd6818e4): Module handles fair value less costs to sell and classifications.

Proposed readiness behavior: Keep biological units and dates exact; observation and market value are not emission certification or custody change.

Preserve pinned shape and ownership; do not infer a product feature from the path or a name match. File-specific preservation: Keep stock, custody, availability, cost and money independent; no physical issue inferred from an observation.

Reconciliation rule: Retain the legacy response as a compatibility view; an evidence-qualified transformation record requires the original asset reference and immutable source revision, never deriving identity from row position or gain equality.

# Integration

```text
qualified upstream component input
   ↓
rust/crates/domains/assets/src/biological_assets.rs
   ↓
declared downstream component or operator
```

# Scalability

No semantic limit is imposed on the supported workload described by this file by this design. Existing limits remain visible compatibility behavior; meter work admitted by the interface explicitly and report a capacity or incomplete outcome.

# Determinism

Use stable identities and explicit ordering/versions; prohibit nondeterministic order from changing persisted meaning or amounts.

# Resource safety

Bound bounded execution and cleanup; release allocations, leases and handles on cancellation or failure. Never weaken current authorization or publish partial success to fit a budget.

# Errors

Report unsupported, invalid or incomplete inputs distinctly; do not convert an unchecked outcome into success.

# Serialization

Encode versioned asset or component identity, exact units and effective cut, and keep observed, calculated and posted states distinguishable.

Carry stable scope, exact units/amounts and immutable source/cut revisions. Separate physical, contractual and financial receipts.

Use the published format if the file defines one; otherwise introduce no new persisted/wire format.

# Testing

File-specific proposed acceptance (NotRun): Two synthetic transformations on A and B with equal reported gains remain separate. A legacy TBD record remains Unlinked, not assigned to either asset.

Proposed acceptance IDs ASR04, ASR06 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

Proposed acceptance IDs OP04, OP11 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

Pin the actual entry point and compare one valid and one rejected or unavailable baseline case. New or proposed checks are NotRun unless qualifying results are identified below.


---

[Original pinned companion retained verbatim above.]

---

# F0927 · rust/crates/domains/assets/src/biological_assets.rs

[Pinned source](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/domains/assets/src/biological_assets.rs) · [Owning companion](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/domains/assets/src/biological_assets.rs.md)

Source Git blob: c0fe659395cbdce45d20352efe9470eadd6818e4. Companion SHA-256: d364316189680378edbdd02971fdc5a28d099beaebd971417bb92921b6c29796.

[Build context](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/domains/assets/Cargo.toml): vimbai_assets. Review type: source module. Static source verified; runtime NotRun.

### Review anchors

- [fn zero, L25](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/domains/assets/src/biological_assets.rs#L25)
- [fn default_true, L29](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/domains/assets/src/biological_assets.rs#L29)
- [struct BiologicalAsset, L34](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/domains/assets/src/biological_assets.rs#L34)

Local test declarations located: 6; not executed by this card.

### Implementation boundary

**Preserve:** Keep stock, custody, availability, cost and money independent; no physical issue inferred from an observation.

**Component review only:** Verify an actual profile consumer before adding branch-specific behavior; otherwise preserve existing component rules. Path presence is not evidence a profile calls this file.

**Evidence required:** Record the actual caller and current accepted input, return type and side effects for this file-specific anchor. Validate compatible result and a bounded refusal case before any replacement.

[Shared Books contract](../../../platform/books/BOOKS-DESIGN.md) · [Verification and blocker rule](../../../../../.github/workflows/WORKFLOWS-DESIGN.md). Do not replace the repository companion with this card.
