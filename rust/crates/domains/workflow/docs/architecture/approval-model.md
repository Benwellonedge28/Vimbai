# Workflow approval model

**Design only; NotRun.** Required by [Workflow master §83](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/workflow/WORKFLOW-DESIGN.md#L3225-L3250). See the [existing protected workflow source](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/workflow/src/protected_journal.rs). Source existence is not approval of every deployed route. Preserve current Book-scoped tasks and decisions; do not introduce a second Security or ledger authority.

## Bound approval evidence

Workflow tracks a work item and its approval lifecycle. An approval record binds workflow/approval identity and edition, exact requested action and object revision/digest, actor and tenant/Book scope, current policy, evidence, expiry when applicable, and reviewer disposition. Approver eligibility and revocation rely on separately verified platform identity, access-control and Security decisions. A workflow record cannot issue those facts. The effect owner must recheck this binding, authority and freshness before mutation.

| Event | Required outcome |
|---|---|
| Submit | Capture exact request/reference with current scope and declared approval rule. Scope or rule missing goes to refusal or held state; never silently grant. |
| Approve, deny, or ask for evidence | Bind accountable actor, policy and reason. Enforce separation of duties when specified by approved policy; a notification delivery cannot count as a vote. |
| Modify scope, policy binding, draft, or material request contents | Previous approval becomes insufficient for the changed request. Preserve old history; require new scoped approval. |
| Dispatch | Hand off an eligible approval and exact intent to the operation owner. Keep authorization and completion as separate facts. |
| Lose response or restart | Resolve original operation identity and authority, not a new approval to repeat a potential effect. Record unresolved when proof is missing. |

No generic enum or API above is frozen by this draft. Align decision semantics with the existing owner before implementation. **Acceptance:** replay an approval for the same operation, then vary the underlying draft revision while preserving display text. Neither duplicates effects; changed binding cannot authorize mutation. A stale, revoked or out-of-scope approver must not yield positive protection evidence.
