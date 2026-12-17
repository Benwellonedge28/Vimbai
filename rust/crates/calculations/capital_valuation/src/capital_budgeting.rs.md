# Budget appraisal and ranking

Pinned source: [rust/crates/calculations/capital_valuation/src/capital_budgeting.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/calculations/capital_valuation/src/capital_budgeting.rs). Git blob `dd9a6b0fdb6f3b70ea098292d9ebfc1a269329ac`.

**Observed at the pin.** analyse_capital_budget derives NPV and PI; modeled IRR is rate+NPV/investment×.1 rather than solved root.

**Implementation and preservation contract.** Preserve compatibility label but expose evidence distinction; no authorization or recommendation as approval.

**Acceptance and floor.** At rate0 investment100 flow120 NPV20, PI1.2, modeled rate.02; zero investment separate.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../../../review/BATCH-100-CALCULATIONS-COVERAGE.md).


## Batch 103 readiness rider: Approximate IRR cannot drive a qualified rank

[Review scope](../../../../../review/BATCH-103-NUMERICAL-EVIDENCE-PACKET.md). Existing design and scoped repository observations reconciled in this numerical evidence packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `dd9a6b0fdb6f3b70ea098292d9ebfc1a269329ac`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Calculations owns advisory scoring; Finance owns policy and funding decisions.

**Typed input and preconditions:** Scoped immutable ProjectIds, ExactNpvEvidence, optional certified IRR bracket, Currency, RankMethod and stable ties by ProjectId.

**Required result:** Under NpvDescendingV1 rank exact present values, then project ID ascending, and expose IRR separately if qualified. No capital draw, resource reserve or authorization.

**Failure/no-effect boundary:** Do not pass legacy IRR nudge as verified, or map ranked list to an optimal approved portfolio. Unaligned scenarios fail.

**Acceptance cases (NotRun):**

- B103-25-A: Exact NPVs 9.999 and 10.001 both display 10.00 yet second ranks first.
- B103-25-B: Positive legacy IRR proxy with absent qualified evidence remains NotSupplied and cannot change NPV ranking.
