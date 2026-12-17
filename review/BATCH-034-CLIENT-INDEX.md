# Batch 034: Flutter client source and readiness contracts

Public Future-returning declarations in 15 selected Flutter client files. Transport strings are recorded only when found directly in the method source; composed paths and gateway transformations are not guessed. This is static design work, not a passing device test.

**134 contracts**, including **112** with directly identified transport method calls. Bind every server-side claim to its exact deployment profile and independent outcome.
| Member | Client workstream | Transport verbs observed |
|---|---|---|
| [get](batch-034-client/api-api_client--get.md) | api | GET |
| [post](batch-034-client/api-api_client--post.md) | api | POST |
| [postBoundedNoRedirect](batch-034-client/api-api_client--postBoundedNoRedirect.md) | api | Not observed directly |
| [put](batch-034-client/api-api_client--put.md) | api | PUT |
| [delete](batch-034-client/api-api_client--delete.md) | api | DELETE |
| [pendingCount](batch-034-client/sync-sync_service--pendingCount.md) | sync | Not observed directly |
| [syncAll](batch-034-client/sync-sync_service--syncAll.md) | sync | Not observed directly |
| [createJournalEntry](batch-034-client/accounting-accounting_api_service--createJournalEntry.md) | accounting | POST |
| [pushJournalEntryToServer](batch-034-client/accounting-accounting_api_service--pushJournalEntryToServer.md) | accounting | POST |
| [getLedgerIntegrity](batch-034-client/accounting-accounting_api_service--getLedgerIntegrity.md) | accounting | GET |
| [postJournalEntry](batch-034-client/accounting-accounting_api_service--postJournalEntry.md) | accounting | POST |
| [reverseJournalEntry](batch-034-client/accounting-accounting_api_service--reverseJournalEntry.md) | accounting | POST |
| [getJournalEntries](batch-034-client/accounting-accounting_api_service--getJournalEntries.md) | accounting | GET |
| [getJournalEntry](batch-034-client/accounting-accounting_api_service--getJournalEntry.md) | accounting | GET |
| [updateJournalEntry](batch-034-client/accounting-accounting_api_service--updateJournalEntry.md) | accounting | PUT |
| [deleteJournalEntry](batch-034-client/accounting-accounting_api_service--deleteJournalEntry.md) | accounting | DELETE |
| [getCashFlowStatement](batch-034-client/accounting-accounting_api_service--getCashFlowStatement.md) | accounting | GET, POST |
| [getCashMovement](batch-034-client/accounting-accounting_api_service--getCashMovement.md) | accounting | GET |
| [syncOfflineJournalEntries](batch-034-client/accounting-accounting_api_service--syncOfflineJournalEntries.md) | accounting | Not observed directly |
| [createAccount](batch-034-client/accounting-accounting_api_service--createAccount.md) | accounting | POST |
| [pushAccountToServer](batch-034-client/accounting-accounting_api_service--pushAccountToServer.md) | accounting | POST |
| [getAllAccounts](batch-034-client/accounting-accounting_api_service--getAllAccounts.md) | accounting | GET |
| [getAccount](batch-034-client/accounting-accounting_api_service--getAccount.md) | accounting | GET |
| [getTrialBalance](batch-034-client/accounting-accounting_api_service--getTrialBalance.md) | accounting | GET |
| [getIncomeStatement](batch-034-client/accounting-accounting_api_service--getIncomeStatement.md) | accounting | GET |
| [getBalanceSheet](batch-034-client/accounting-accounting_api_service--getBalanceSheet.md) | accounting | GET |
| [getGeneralLedger](batch-034-client/accounting-accounting_api_service--getGeneralLedger.md) | accounting | GET |
| [getLedgerAccountBalance](batch-034-client/accounting-accounting_api_service--getLedgerAccountBalance.md) | accounting | GET |
| [connectBank](batch-034-client/banking-banking_api_service--connectBank.md) | banking | POST |
| [getConnections](batch-034-client/banking-banking_api_service--getConnections.md) | banking | GET |
| [syncTransactions](batch-034-client/banking-banking_api_service--syncTransactions.md) | banking | POST |
| [getTransactions](batch-034-client/banking-banking_api_service--getTransactions.md) | banking | GET |
| [reconcileTransaction](batch-034-client/banking-banking_api_service--reconcileTransaction.md) | banking | POST |
| [disconnect](batch-034-client/banking-banking_api_service--disconnect.md) | banking | DELETE |
| [refreshBooksFromServer](batch-034-client/books-book_sync_service--refreshBooksFromServer.md) | books | GET |
| [localBooks](batch-034-client/books-book_sync_service--localBooks.md) | books | Not observed directly |
| [createBook](batch-034-client/books-book_sync_service--createBook.md) | books | POST |
| [publishDevicePublicKey](batch-034-client/books-book_sync_service--publishDevicePublicKey.md) | books | PUT |
| [findPerson](batch-034-client/books-book_sync_service--findPerson.md) | books | GET |
| [inviteMemberByUsername](batch-034-client/books-book_sync_service--inviteMemberByUsername.md) | books | Not observed directly |
| [fetchPublicKey](batch-034-client/books-book_sync_service--fetchPublicKey.md) | books | GET |
| [wrapBookKeyFor](batch-034-client/books-book_sync_service--wrapBookKeyFor.md) | books | Not observed directly |
| [bookKeyFor](batch-034-client/books-book_sync_service--bookKeyFor.md) | books | Not observed directly |
| [wrapBookKeyForSelf](batch-034-client/books-book_sync_service--wrapBookKeyForSelf.md) | books | Not observed directly |
| [unwrapBookKey](batch-034-client/books-book_sync_service--unwrapBookKey.md) | books | Not observed directly |
| [updateBook](batch-034-client/books-book_sync_service--updateBook.md) | books | PUT |
| [acceptInvite](batch-034-client/books-book_sync_service--acceptInvite.md) | books | POST |
| [inviteMember](batch-034-client/books-book_sync_service--inviteMember.md) | books | POST |
| [deleteBook](batch-034-client/books-book_sync_service--deleteBook.md) | books | DELETE |
| [leaveBook](batch-034-client/books-book_sync_service--leaveBook.md) | books | POST |
| [activity](batch-034-client/books-book_sync_service--activity.md) | books | GET |
| [updateMember](batch-034-client/books-book_sync_service--updateMember.md) | books | PUT |
| [members](batch-034-client/books-book_sync_service--members.md) | books | GET |
| [enqueueEntry](batch-034-client/books-book_sync_service--enqueueEntry.md) | books | Not observed directly |
| [syncBook](batch-034-client/books-book_sync_service--syncBook.md) | books | Not observed directly |
| [syncAllSharedBooks](batch-034-client/books-book_sync_service--syncAllSharedBooks.md) | books | Not observed directly |
| [readEntries](batch-034-client/books-book_sync_service--readEntries.md) | books | Not observed directly |
| [createBudget](batch-034-client/budgeting-finance_api_service--createBudget.md) | budgeting | Not observed directly |
| [getBudgets](batch-034-client/budgeting-finance_api_service--getBudgets.md) | budgeting | Not observed directly |
| [getBudgetById](batch-034-client/budgeting-finance_api_service--getBudgetById.md) | budgeting | Not observed directly |
| [createBudgetItem](batch-034-client/budgeting-finance_api_service--createBudgetItem.md) | budgeting | Not observed directly |
| [getBudgetVarianceAnalysis](batch-034-client/budgeting-finance_api_service--getBudgetVarianceAnalysis.md) | budgeting | POST |
| [getFinancialRatios](batch-034-client/budgeting-finance_api_service--getFinancialRatios.md) | budgeting | POST |
| [syncOfflineData](batch-034-client/budgeting-finance_api_service--syncOfflineData.md) | budgeting | Not observed directly |
| [plans](batch-034-client/budgeting-spending_plan_service--plans.md) | budgeting | GET |
| [plan](batch-034-client/budgeting-spending_plan_service--plan.md) | budgeting | GET |
| [variance](batch-034-client/budgeting-spending_plan_service--variance.md) | budgeting | GET |
| [keep](batch-034-client/budgeting-spending_plan_service--keep.md) | budgeting | POST |
| [remove](batch-034-client/budgeting-spending_plan_service--remove.md) | budgeting | DELETE |
| [accounts](batch-034-client/cashbook-cashbook_service--accounts.md) | cashbook | GET |
| [position](batch-034-client/cashbook-cashbook_service--position.md) | cashbook | GET |
| [entries](batch-034-client/cashbook-cashbook_service--entries.md) | cashbook | GET |
| [addAccount](batch-034-client/cashbook-cashbook_service--addAccount.md) | cashbook | POST |
| [record](batch-034-client/cashbook-cashbook_service--record.md) | cashbook | POST |
| [reconciliations](batch-034-client/cashbook-cashbook_service--reconciliations.md) | cashbook | GET |
| [reconcile](batch-034-client/cashbook-cashbook_service--reconcile.md) | cashbook | POST |
| [markReconciled](batch-034-client/cashbook-cashbook_service--markReconciled.md) | cashbook | PUT |
| [listGroups](batch-034-client/group-savings-group_savings_service--listGroups.md) | group-savings | GET |
| [createGroup](batch-034-client/group-savings-group_savings_service--createGroup.md) | group-savings | POST |
| [getGroup](batch-034-client/group-savings-group_savings_service--getGroup.md) | group-savings | GET |
| [listMembers](batch-034-client/group-savings-group_savings_service--listMembers.md) | group-savings | GET |
| [addMember](batch-034-client/group-savings-group_savings_service--addMember.md) | group-savings | POST |
| [contribute](batch-034-client/group-savings-group_savings_service--contribute.md) | group-savings | POST |
| [listContributions](batch-034-client/group-savings-group_savings_service--listContributions.md) | group-savings | GET |
| [advanceCycle](batch-034-client/group-savings-group_savings_service--advanceCycle.md) | group-savings | POST |
| [listPayouts](batch-034-client/group-savings-group_savings_service--listPayouts.md) | group-savings | GET |
| [listCustomers](batch-034-client/invoicing-invoicing_service--listCustomers.md) | invoicing | GET |
| [createCustomer](batch-034-client/invoicing-invoicing_service--createCustomer.md) | invoicing | POST |
| [updateCustomer](batch-034-client/invoicing-invoicing_service--updateCustomer.md) | invoicing | PUT |
| [removeCustomer](batch-034-client/invoicing-invoicing_service--removeCustomer.md) | invoicing | DELETE |
| [listInvoices](batch-034-client/invoicing-invoicing_service--listInvoices.md) | invoicing | GET |
| [raiseInvoice](batch-034-client/invoicing-invoicing_service--raiseInvoice.md) | invoicing | POST |
| [recordPayment](batch-034-client/invoicing-invoicing_service--recordPayment.md) | invoicing | POST |
| [paymentEntriesFor](batch-034-client/invoicing-invoicing_service--paymentEntriesFor.md) | invoicing | GET |
| [paymentsFor](batch-034-client/invoicing-invoicing_service--paymentsFor.md) | invoicing | Not observed directly |
| [myOrgs](batch-034-client/npo-npo_scale_service--myOrgs.md) | npo | GET |
| [createOrg](batch-034-client/npo-npo_scale_service--createOrg.md) | npo | POST |
| [orgBook](batch-034-client/npo-npo_scale_service--orgBook.md) | npo | GET |
| [orgFeatures](batch-034-client/npo-npo_scale_service--orgFeatures.md) | npo | GET |
| [addDonor](batch-034-client/npo-npo_scale_service--addDonor.md) | npo | POST |
| [addDonation](batch-034-client/npo-npo_scale_service--addDonation.md) | npo | POST |
| [positionReport](batch-034-client/npo-npo_scale_service--positionReport.md) | npo | GET |
| [activitiesReport](batch-034-client/npo-npo_scale_service--activitiesReport.md) | npo | GET |
| [addRevenue](batch-034-client/npo-npo_scale_service--addRevenue.md) | npo | POST |
| [addVendor](batch-034-client/npo-npo_scale_service--addVendor.md) | npo | POST |
| [recordPurchase](batch-034-client/npo-npo_scale_service--recordPurchase.md) | npo | POST |
| [payPurchase](batch-034-client/npo-npo_scale_service--payPurchase.md) | npo | POST |
| [creditorsReport](batch-034-client/npo-npo_scale_service--creditorsReport.md) | npo | GET |
| [getShareholders](batch-034-client/npo-npo_scale_service--getShareholders.md) | npo | GET |
| [verifyReceipt](batch-034-client/npo-npo_scale_service--verifyReceipt.md) | npo | GET |
| [mine](batch-034-client/organisations-organisation_service--mine.md) | organisations | GET |
| [create](batch-034-client/organisations-organisation_service--create.md) | organisations | POST |
| [moveBook](batch-034-client/organisations-organisation_service--moveBook.md) | organisations | PUT |
| [makePrivate](batch-034-client/organisations-organisation_service--makePrivate.md) | organisations | DELETE |
| [books](batch-034-client/organisations-organisation_service--books.md) | organisations | GET |
| [ofBook](batch-034-client/organisations-organisation_service--ofBook.md) | organisations | Not observed directly |
| [position](batch-034-client/payables-payables_service--position.md) | payables | GET |
| [record](batch-034-client/payables-payables_service--record.md) | payables | POST |
| [check](batch-034-client/payables-payables_service--check.md) | payables | POST |
| [run](batch-034-client/payroll-payroll_service--run.md) | payroll | Not observed directly |
| [postRun](batch-034-client/payroll-payroll_service--postRun.md) | payroll | POST |
| [listRecurring](batch-034-client/personal-finance-personal_finance_service--listRecurring.md) | personal-finance | GET |
| [createRecurring](batch-034-client/personal-finance-personal_finance_service--createRecurring.md) | personal-finance | POST |
| [runRecurring](batch-034-client/personal-finance-personal_finance_service--runRecurring.md) | personal-finance | POST |
| [deleteRecurring](batch-034-client/personal-finance-personal_finance_service--deleteRecurring.md) | personal-finance | DELETE |
| [listDebts](batch-034-client/personal-finance-personal_finance_service--listDebts.md) | personal-finance | GET |
| [createDebt](batch-034-client/personal-finance-personal_finance_service--createDebt.md) | personal-finance | POST |
| [payDebt](batch-034-client/personal-finance-personal_finance_service--payDebt.md) | personal-finance | POST |
| [portfolio](batch-034-client/personal-finance-personal_finance_service--portfolio.md) | personal-finance | GET |
| [createInvestment](batch-034-client/personal-finance-personal_finance_service--createInvestment.md) | personal-finance | POST |
| [trade](batch-034-client/personal-finance-personal_finance_service--trade.md) | personal-finance | POST |
| [updatePrice](batch-034-client/personal-finance-personal_finance_service--updatePrice.md) | personal-finance | POST |
| [brackets](batch-034-client/personal-finance-personal_finance_service--brackets.md) | personal-finance | GET |
| [estimateTax](batch-034-client/personal-finance-personal_finance_service--estimateTax.md) | personal-finance | POST |
