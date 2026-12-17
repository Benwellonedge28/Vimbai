# Batch 031: observed financial and planning route boundaries

Static source only. No live gateway paths, test passes, permissions or production behavior were verified. Before adding a new alias, prove one-to-one operation, owner and effect mapping.

| Source distinction | Preservation consequence |
|---|---|
| [Different third alias](../review/batch-031-routes/equity-post-declare_ordinary_dividend.md) | Ordinary dividend declaration has both flat and /records forms plus a flat /declare alias; pay uses different addresses. Scope and receipts matter on every supported form. |
| [Internal bookkeeping, not money movement](../review/batch-031-routes/treasury-post-move_cash.md) | Cash Management transfer addresses share a handler in the selected source. The local stored result is not external settlement, and no payment initiation is authorized. |
| [NPO Book affiliation versus authority](../review/batch-031-routes/npo-post-post_npo_scale_org_book_link.md) | NPO Scale records a Book relationship through a named association operation. That must not create another ownership system or widen permission to read the underlying Book. |
| [Decision model, not execution](../review/batch-031-routes/finance-post-quick_continue_shutdown.md) | Continue/shutdown quick-analysis registrations share an analytical handler. Preserve inert results and verify independently that an analysis does not take an operational action. |
