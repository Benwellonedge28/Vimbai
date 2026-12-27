// What a budget is compared with: the figures the ledger holds for the accounts its lines name.
//
// The engine works out what each account did over the period and sends it as `activity`, on the account's own side and without
// the entry that closes a year. This only puts that figure beside the budget. A line whose account the ledger does not hold is
// sent without an actual, never as zero, so the engine can name it.
import 'package:vimbai_mobile_client/core/api/amount.dart';
import 'package:vimbai_mobile_client/features/accounting/data/general_ledger.dart';
import 'package:vimbai_mobile_client/features/budgeting/models/finance_models.dart';

/// The lines of the comparison, in the order of the budget.
///
/// Lines that name the same account become one line: the ledger has one figure for the account, and giving it to each of them
/// would count the spending twice. The chart decides whether an account is income, because a budget line starts as an expense
/// unless somebody changes it.
List<Map<String, dynamic>> budgetComparison(
  List<BudgetItem> items,
  GeneralLedgerReport? ledger,
) {
  final held = {
    for (final account in ledger?.accounts ?? const <GeneralLedgerAccount>[])
      account.accountNumber: account,
  };
  final groups = <String, List<BudgetItem>>{};
  for (final (place, item) in items.indexed) {
    final number = item.accountNumber.trim();
    // a line without an account stands by itself; the space keeps its key apart from every account number
    groups.putIfAbsent(number.isEmpty ? ' $place' : number, () => []).add(item);
  }
  return [
    for (final MapEntry(key: number, value: lines) in groups.entries)
      {
        'account_id': number.trim() == number ? number : '',
        'description': lines.map((line) => line.category).join(', '),
        'budget': ExactAmount.sum(
          lines.map((line) => line.budgetedAmount),
        ).toLedgerString(),
        'actual': held[number]?.activity?.toLedgerString(),
        'budget_type': held[number]?.accountType ?? lines.first.budgetType,
      },
  ];
}
