# Book snapshots and consistent cuts

Design draft at `ddae2b599eecf9032955ce2d6fa2698e358ccd1d`. Books coordinates snapshots; it does not invent commits or independently reconstruct component authority.

A request fixes Book identity, authorized component scope, purpose (inspection, backup or export), requested checkpoint constraints, resource budget and cancellation. Resolve fresh authority and required component dependencies before pinning. Each component must supply an immutable owner-issued view and checkpoint proof that can be related to the selected storage/ledger cut. Wall time and arbitrary revision sorting cannot replace that relation.

1. Pin the authoritative cut before observing data for a consistent snapshot; record Book, component inventory and exact versions.
2. Ask each required owner for its immutable view, exact covered scope and compatibility with the cut. Record presence or explicit omission; don't turn an unsupported read into a successful empty snapshot.
3. Classify the result as a consistent snapshot, an explicitly scoped mixed/incomplete inspection candidate where authorized, or a refusal. Mixed-time data isn't a complete recovery point. An optional component becomes required if the requested profile or another required component depends on it.
4. Bind the final descriptor to the exact owner evidence, scope and retention/expiry. Recheck disclosure for any later view or export. Release pins after verified handoff, cancellation, failure or expiry per holder custody; an expired pin cannot support a new read.

A writer committing after the pinned cut remains outside the capture; the snapshot is not proof that the transaction never happened. The snapshot does not acquire a write lease. Recovery-grade scope must include authoritative records, integrity evidence and outcome identities required at the cut. For an incremental snapshot prove the exact approved predecessor and covered changes; no best-effort predecessor choice.

NotRun: pin cut C; commit one transaction beyond C while another owner produces its view. An independent reader sees only C-consistent state; if that owner cannot provide C compatibility, no complete snapshot is emitted and all acquired pins are released. Repeat with selective scope and verify omissions cannot appear as full coverage.
