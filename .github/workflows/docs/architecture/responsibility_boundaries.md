# Ownership

This file owns the design contract for workflow orchestration versus source owner mapping within repository engineering and governance. Planned owner-local location: `.github/workflows/docs/architecture/responsibility_boundaries.md`. Exact master anchor: `.github/workflows/WORKFLOWS-DESIGN.md:1872`. This is a proposed engineering design, not adopted policy, current executable behavior, or verification evidence.

# Does not own

This file does not own branch mutations, workflow execution, repository settings, CI runs, grant issuance, approval of changes, release publication or actual governance policy; the relevant external provider and repository owner supply authoritative outcomes.

# Invariants

- Workflows orchestrate owner tools, not independent business authority.
- Preserve scoped identities, exact source edition, authoritative result provenance and review status independently. A missing or unsupported reference remains explicit; it is not a qualified success.

# Integration

```text
pinned repository observation and declared owner references
    ↓
workflow orchestration versus source owner mapping
    ↓
engineering reviewer or approved repository tool
```

Producer supplies exact reference scope and revision. The consumer receives a descriptive state or comparison finding, not an instruction to perform an external effect.

# Scalability

No semantic limit is imposed on valid workflow orchestration versus source owner mapping records. Configurable page, temporary storage and review-work budgets may defer or interrupt review; continuation retains the original revision and scope. Explicitly distinguish partial and complete evidence.

# Determinism

Pin source snapshot, identity, declared edition and relevant observation cut before resolving workflow_ref. Use stable identity order for record comparisons, preserve distinct revisions, and retain unresolved conflicts rather than selecting an arrival-order winner.

# Resource safety

Read only the scoped metadata needed for the check. Keep secrets and private evidence out of artifacts; reference protected results opaquely. No repository or production mutation is performed. Validate referenced inputs within configured resource budgets and retain incomplete or interrupted status without corrupting previous records.

# Errors

Distinguish missing reference, version or scope mismatch, unsupported schema, conflicting evidence, incomplete observation and unavailable authoritative outcome. Do not synthesize a successful result from absence or unknown status; report the specific invariant mismatch without private diagnostics.

# Serialization

Version a descriptive envelope with `workflow_ref, owner_ref, operation_ref, evidence_ref`, source edition, result kind and review status. Identifiers are opaque stable references rather than display labels; digests identify actual bytes where required. Preserve explicit absent, Unknown, NotRun, Blocked, Failed and independently confirmed outcomes without collapsing them.

# Testing

Proposed synthetic case EXT140-347 (NotRun): Workflow green but ledger test NotRun; no financial qualification. Check the named scoped observations before and after comparison and retain exact historical evidence. A result for a changed scope or input revision must not inherit the earlier qualification. No executable test or real operation has been performed.

---

## Reconciled verification requirements

> Merged unchanged from the former `docs/trust-ci/` companion. These requirements add to those above and do not change an active workflow.

## responsibility boundaries

**Design candidate: Proposed / NotRun.**  
**Trace:** [Pinned master, 75. Expanded nested documentation structure](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/.github/workflows/WORKFLOWS-DESIGN.md#L1872) · Git blob e02ac5c90345f3a8b3191e0272b63d48482ba996. [Reconciled master](../../WORKFLOWS-DESIGN.md) · [Implementation and non-regression gates](../../../../review/BATCH-040-IMPLEMENTATION-GATES.md).

### Required behavior

Workflow orchestrates checks; release approves promotion; deployment owner confirms actual target

### Existing behavior and boundary

Pinned production CD contains a deployment skip when kubeconfig is absent. A non-failing run under such a branch is not a rollout, nor proof of candidate provenance or a rollback qualification. [Baseline evidence](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/.github/workflows/cd-production.yml#L61).

This contract adds a requirement or supplies an owner handoff. Before changing an existing interface, keep the admitted identities, exact data, legacy scopes and owner outcomes characterized and map any intentional incompatibility. Read-only or observational steps make no authoritative changes. If this contract has a mutating step, use the existing scoped operation identity and original owner result; pre-handoff refusal causes no effect, and post-handoff uncertainty is not a terminal rejection.

### Acceptance fixture and rejection

Substitute CI status for target receipt and verify promotion remains unresolved

Exercise the named record or action in a private synthetic profile; capture which owner actually handled it and its scoped pre/post state or observe that it never received a call. Pin the candidate, input generation, and exact operating profile; run negative and compatibility checks before reporting Pass. If the owner/effect is not independently provable, keep qualification closed under the linked gate sequence.
