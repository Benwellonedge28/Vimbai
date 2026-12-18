# Vimbai TRUST repository documentation upgrade

This is a full Batch 117-derived design upgrade candidate, not the prior two-file PR. Baseline commit: `ddae2b599eecf9032955ce2d6fa2698e358ccd1d`. It adds planned designs and per-file companions and preserves the exact active repository text before adding targeted implementation handoff requirements. The expanded Domain Identity master is included (not replaced by the shorter master). No runtime implementation, active workflow, dependency or config change is included.

[Full repository path register](BATCH-118-REPOSITORY-PATH-REGISTER.md) · [Implementation and verification handoff](BATCH-117-IMPLEMENTATION-HANDOFF.md) · [File-to-contract evidence](BATCH-116-FILE-EVIDENCE-REGISTER.md)

## Release gates

- Keep repository documents outside the candidate untouched. Do not overwrite Revision 211, replace the governing Security contract, or infer feature equivalence from positional text matches or archive integrity. Where existing authority and a proposed note conflict, current authority governs until the owner reconciles them.
- Treat review cards and notices under `review/` as linked acceptance material, not parallel production authorities. Resolve all named component gaps before accepting a scope. The Books master names 31 existing companion documents in the design bundle; open-ended directory families require separate inventory. Books production acceptance has not advanced.
- For any actual code implementation, require safe Rust, adjacent contracts, deterministic fixtures, owner observations and verified migration/rollback in the stated target/profile. Runtime is NotRun for this design archive.
- Apply this ZIP through a scoped Repository Manager assignment on a fresh branch at the specified base. Preview expected paths and original Git blob hashes, apply in verified batches to one branch, inspect the final diff for Markdown-only content and preservation, then open one PR. Use staging only after separate approval; no merge is authorized.

## Protected workflow directory

The CI design and per-workflow Markdown companions are in `docs/trust-ci/`. The existing workflow design at `.github/workflows/WORKFLOWS-DESIGN.md` is not modified. Active definitions and actions are unchanged. This folder relocation is required by Repository Manager scope enforcement.


## Revision 211 source and approval update

The four supplied parts have now been verified. See [preservation evidence and remaining decisions](BATCH-118-REV211-RECONCILIATION.md). No approved standalone Security contract is available; the candidate consolidates the named archive sources and still requires approval. Neither the source archive nor existing repository text is retired.
