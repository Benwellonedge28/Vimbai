// What the app asks the engine for the financial ratios, and what it makes of the answer.
import 'package:flutter_test/flutter_test.dart';
import 'package:vimbai_mobile_client/core/api/amount.dart';
import 'package:vimbai_mobile_client/features/accounting/models/accounting_models.dart';
import 'package:vimbai_mobile_client/features/budgeting/data/financial_ratios_exchange.dart';

BalanceSheetItem _held(String name, String amount) =>
    BalanceSheetItem(category: name, amount: ExactAmount.parse(amount));

IncomeStatementItem _moved(String name, String amount) =>
    IncomeStatementItem(category: name, amount: ExactAmount.parse(amount));

Map<String, dynamic> _ask({
  required List<BalanceSheetItem> assets,
  required List<BalanceSheetItem> liabilities,
}) => financialRatiosRequest(
  companyId: 'book-1',
  endDate: DateTime(2026, 3, 31),
  balanceSheet: BalanceSheet(
    asOfDate: DateTime(2026, 3, 31),
    assets: assets,
    liabilities: liabilities,
    equity: [_held('Capital', '10')],
    totalAssets: ExactAmount.sum(assets.map((i) => i.amount)),
    totalLiabilities: ExactAmount.sum(liabilities.map((i) => i.amount)),
    totalEquity: ExactAmount.parse('10'),
    totalLiabilitiesEquity: ExactAmount.parse('10'),
  ),
  incomeStatement: IncomeStatement(
    startDate: DateTime(2026, 1, 1),
    endDate: DateTime(2026, 3, 31),
    revenues: [_moved('Sales', '100')],
    expenses: [
      _moved('Cost of Goods Sold', '40'),
      _moved('Interest Expense', '5'),
      _moved('Income Tax', '10'),
    ],
    netIncome: ExactAmount.parse('45'),
  ),
);

void main() {
  test(
    'current accounts are known by their names, and every digit is sent',
    () {
      final asked = _ask(
        assets: [
          _held('Cash', '123456789012345678901.05'),
          _held('Bank', '1'),
          _held('Inventory', '2'),
          _held('Equipment', '50'),
          _held('Non-current investments', '70'),
        ],
        liabilities: [
          _held('Accounts Payable', '3'),
          _held('Loans Payable', '9'),
          _held('Accrued Expenses', '1'),
        ],
      );
      final sheet = asked['balance_sheet'] as Map<String, dynamic>;
      expect(sheet['current_assets'], '123456789012345678904.05');
      expect(sheet['current_liabilities'], '4.00');
      expect(sheet['cash'], '123456789012345678902.05');
      expect(sheet['accounts_payable'], '3.00');
      expect(sheet['total_debt'], '13.00');
      expect(asked['period'], '2026-03');
      final income = asked['income_statement'] as Map<String, dynamic>;
      expect(income['ebit'], '60.00');
      expect(income['cogs'], '40.00');
    },
  );

  test('a side with no known current account is not said to be zero', () {
    final asked = _ask(
      assets: [_held('Equipment', '50')],
      liabilities: const [],
    );
    final sheet = asked['balance_sheet'] as Map<String, dynamic>;
    expect(sheet['current_assets'], isNull);
    expect(sheet['current_liabilities'], '0.00');
  });

  test('a ratio that was not worked out stays unknown', () {
    final report = financialRatiosReport(
      {
        'liquidity_ratios': {
          'current_ratio': '1.5000',
          'quick_ratio': null,
          'working_capital': '123456789012345678901.05',
        },
        'profitability_ratios': {'net_margin': '8.00'},
        'valuation_ratios': {'pe_ratio': null},
      },
      startDate: DateTime(2026, 1, 1),
      endDate: DateTime(2026, 3, 31),
    );
    expect(report.liquidity.currentRatio, 1.5);
    expect(report.liquidity.quickRatio, isNull);
    expect(
      report.liquidity.workingCapital.toString(),
      '123456789012345678901.05',
    );
    expect(report.profitability.netProfitMargin, 0.08);
    expect(report.marketValue.priceToEarningsRatio, isNull);
    expect(report.solvency.debtToEquityRatio, isNull);
  });
}
