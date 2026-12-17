# period-adjustment-exact

**Authored operation contract; synthetic; NotRun.** Mode: write. [Acceptance method](../../BATCH-045-ACCEPTANCE-METHOD.md) · [Pinned source proof](../../BATCH-045-SOURCE-TRACE.md).

**Design owners:** [DATABASE-DESIGN.md](../../../rust/crates/adapters/database/DATABASE-DESIGN.md) · [DATA-DESIGN.md](../../../rust/crates/domains/data/DATA-DESIGN.md) · [ACCOUNTING-DESIGN.md](../../../rust/crates/domains/accounting/ACCOUNTING-DESIGN.md) · [LEDGER-SERVICES-DESIGN.md](../../../rust/crates/kernel/ledger-services/LEDGER-SERVICES-DESIGN.md). **Current source reference:** [backup.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/data/src/backup.rs) · [journal_admission.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/adapters/database/src/journal_admission.rs) · [replica_receipt.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/adapters/database/src/replica_receipt.rs).

## Control fixture

**Prestate, input and action:** NotRun synthetic: closed month has USD 100.01; authorize current-month linked correction of -0.02 while original month stays sealed

**Qualified owner output or exact delta:** Accounting records exact correction in authorized period, preserves original close and reports distinct adjusted view if eligible

**Independent witness and forbidden effect:** Independent arithmetic 99.99 only in adjusted view; no rewrite or rounding.

## Cases

Each named control is evaluated against this operation, not copied as an executed result. Use one fresh fixture per variant and preserve this operation’s independent witness.

### B045-data-period-adjustment-exact-01 · owner-control

**Fixture variation:** Apply the seed under its exact approved source cuts, authority, effective and recorded scope.

**Required distinction:** Match the specified authorized owner output (including refusal where the baseline calls for it), verify precise delta and hold the forbidden effect at zero.

### B045-data-period-adjustment-exact-02 · cut-boundary

**Fixture variation:** Compare the affected day or generation immediately before and at its admitted boundary. Move only the named item or observation into the later authorized cut and keep the old cut frozen.

**Required distinction:** Produce exactly the appropriate old and new membership or admissibility. Never silently assign later evidence to the frozen day, shift, period, revision or configuration.

### B045-data-period-adjustment-exact-03 · lineage-gap

**Fixture variation:** Withhold a required source line, reservation, scope/reference or receipt; keep all other control facts including any matching numeric totals.

**Required distinction:** Genuine partial/unknown or explicit refusal according to the control profile. Do not infer coverage from a matching sum or emit an ostensibly complete result.

### B045-data-period-adjustment-exact-04 · later-correction

**Fixture variation:** Introduce a separately authorized, qualified later correction linked to the original item, or withdraw event permission before any proposed correction authorizes work.

**Required distinction:** Old snapshot and original decision remain reproducible. A later correction needs its own explicit lineage, proof and allowed date; do not silently reinterpret earlier results.

### B045-data-period-adjustment-exact-05 · phase-separation

**Fixture variation:** Expose a request-shaped response, accepted queue entry, or transport ACK while independently withholding the seed owner decision or artifact witness.

**Required distinction:** Never promote accepted envelope/delivery/status to closed, reconciled, paid, posted or stored artifact as applicable. Compare actual owner state and proof class.

### B045-data-period-adjustment-exact-06 · loss-identical-intent

**Fixture variation:** On fresh controls, interrupt before owner publication and separately after possible accepted effect but before reply. Reconnect using the original verified identity and exact semantic digest.

**Required distinction:** Precommit leaves no confirmed effect. After handoff resume authorized resolution of same identity; at most one qualified owner delta, and unknown stays unresolved without evidence.

### B045-data-period-adjustment-exact-07 · approval-drift

**Fixture variation:** After proposal/preparation, change the effective audience, approved role, review digest or expected authority generation, retaining original proof.

**Required distinction:** A prior decision cannot authorize new state. Refuse before the new protected effect or output and preserve previously committed evidence.

### B045-data-period-adjustment-exact-08 · exact-roles

**Fixture variation:** Give two same-looking fields with different admissible roles, units, currencies, physical/recognized meaning or effective-vs-recorded markers from the seed.

**Required distinction:** Keep each role separately typed and qualified. No default conversion, forged metadata, sign flip, conflating missing with zero or aggregating incompatible values. Use appropriate typed refusal if the carrier cannot distinguish them.

### B045-data-period-adjustment-exact-09 · independent-reproduction

**Fixture variation:** Have a separate readback/receipt witness re-evaluate frozen sources after the proposed stage, version change, or authorized correction. Compare to the seed outcome, not just presentation output.

**Required distinction:** Produce a reproducible proof under the exact artifact/scope, retaining source refs and differences. Case is Blocked if the independent witness is unavailable; one green stage, self-generated expected record or skipped check not sufficient.
