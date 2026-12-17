# Workflow compensation model

**Proposed · NotRun.** Named by [Workflow master §83](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/workflow/WORKFLOW-DESIGN.md#L3225-L3250).

Compensation is a fresh, auditable business action proposed against a verified original effect. It is not deletion, rollback by editing history, or a blanket reversal credential. Workflow coordinates when to request it; the owning domain decides whether compensation is permissible, and Security validates current scope, authority and any approval requirements. Ledger Services and Ledger Core retain their existing financial authority; the persistence adapter verifies durable result. An external payment observation does not authorize Vimbai to move funds.

For each eligible step bind original effect receipt and revision, proposed corrective intent, scope, allowed owner, ordering dependencies and a new operation identity. If earlier work can only be reconciled manually, record that result rather than inventing a reverse operation. Stop when original effect is unknown, permission revoked, dependency conflicted, or the domain states action is irreversible. Retry the same authorized compensation only under the owner's replay rule; changed intent requires current approval.

**Acceptance:** if an original effect is only suspected, no compensation dispatch is allowed. For a proven effect, repeated receipt delivery must not create a second correction. Exercise a partially compensated process and verify unrelated committed facts remain unchanged. An independent reviewer checks linkage and authorizes further action only under the owning policy. All target tests remain NotRun.
