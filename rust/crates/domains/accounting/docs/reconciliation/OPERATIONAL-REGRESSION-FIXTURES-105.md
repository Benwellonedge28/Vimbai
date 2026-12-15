# Operational regression fixtures 105

Twelve proposed, unexecuted scenarios.

- F105-01: Concurrent commit between two statement reads must not mix revisions.
- F105-02: Open period report and closed period report at identical pinned inputs have identical amounts.
- F105-03: Late December fact learned in January is absent from December as-known report but eligible in corrected report.
- F105-04: Replay with original knowledge cutoff reproduces original result after policy revision.
- F105-05: Missing subsidiary snapshot yields incomplete consolidation, not zero subsidiary balances.
- F105-06: Cash flow opening plus classified movements reconciles to closing cash at consistent scope.
- F105-07: Timeout after durable commit resolves original receipt without second posting.
- F105-08: Approved intent with no receipt remains uncommitted or unknown, never certified as posted.
- F105-09: Previously unknown authorised consumer submits same fact and gets same semantic decision.
- F105-10: Unsupported mandatory schema revision fails before financial side effects.
- F105-11: Changing amount after approval invalidates approval binding.
- F105-12: Concurrent policy revision cannot silently replace pinned policy in approved decision.