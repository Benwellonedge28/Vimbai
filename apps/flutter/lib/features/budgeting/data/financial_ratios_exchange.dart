import 'package:vimbai_mobile_client/core/api/amount.dart';
import 'package:vimbai_mobile_client/features/accounting/models/accounting_models.dart';
import 'package:vimbai_mobile_client/features/budgeting/models/finance_models.dart';

/// What the engine is asked for the financial ratios, and how its answer is read.
///
/// The Book does not say which of its accounts are current. They are known by their names here, so an account with an unusual
/// name is not counted, and when no account of a side is known the figure is sent as null rather than as zero.
///
/// Every amount leaves as its own digits. A ratio the engine could not work out is null and stays null.
Map<String, dynamic> financialRatiosRequest({
  required String companyId,
  required DateTime endDate,
  required BalanceSheet balanceSheet,
  required IncomeStatement incomeStatement,
}) {
  final assets = balanceSheet.assets;
  final debts = balanceSheet.liabilities;
  final expenses = incomeStatement.expenses;
  bool named(String category, List<String> words) =>
      words.any(category.toLowerCase().contains);
  ExactAmount held(List<BalanceSheetItem> items, List<String> words) =>
      ExactAmount.sum(
        items.where((i) => named(i.category, words)).map((i) => i.amount),
      );
  ExactAmount spent(List<String> words) => ExactAmount.sum(
    expenses.where((i) => named(i.category, words)).map((i) => i.amount),
  );
  String? current(
    List<BalanceSheetItem> items,
    bool Function(String category) isCurrent,
  ) {
    final known = items.where((i) => isCurrent(i.category));
    if (known.isEmpty && items.isNotEmpty) return null;
    return ExactAmount.sum(known.map((i) => i.amount)).toString();
  }

  bool saysCurrent(String category) =>
      named(category, const ['current']) &&
      !named(category, const ['non-current', 'non current', 'noncurrent']);

  final interest = spent(const ['interest']);
  final tax = spent(const ['income tax', 'corporate tax', 'profit tax']);
  return {
    'company_id': companyId,
    'period': '${endDate.year}-${endDate.month.toString().padLeft(2, '0')}',
    'balance_sheet': {
      'current_assets': current(
        assets,
        (c) =>
            saysCurrent(c) ||
            named(c, const [
              'cash',
              'bank',
              'receivable',
              'inventory',
              'stock',
              'prepaid',
              'marketable',
              'securit',
            ]),
      ),
      'current_liabilities': current(
        debts,
        (c) =>
            saysCurrent(c) ||
            named(c, const ['accrued', 'overdraft']) ||
            (named(c, const ['payable']) &&
                !named(c, const ['loan', 'mortgage', 'bond'])),
      ),
      'total_assets': balanceSheet.totalAssets.toString(),
      'total_debt': ExactAmount.sum(debts.map((i) => i.amount)).toString(),
      'total_equity': ExactAmount.sum(
        balanceSheet.equity.map((i) => i.amount),
      ).toString(),
      'inventory': held(assets, const ['inventory', 'stock']).toString(),
      'cash': held(assets, const ['cash', 'bank']).toString(),
      'marketable_securities': held(assets, const [
        'marketable',
        'securit',
      ]).toString(),
      'accounts_receivable': held(assets, const ['receivable']).toString(),
      'accounts_payable': held(debts, const ['accounts payable']).toString(),
    },
    'income_statement': {
      'revenue': ExactAmount.sum(
        incomeStatement.revenues.map((i) => i.amount),
      ).toString(),
      'net_income': incomeStatement.netIncome.toString(),
      // what was earned before the interest and the tax on it were taken off
      'ebit': (incomeStatement.netIncome + interest + tax).toString(),
      'cogs': spent(const [
        'cost of goods',
        'cost of sales',
        'cogs',
      ]).toString(),
      'interest_expense': interest.toString(),
    },
  };
}

/// The engine's answer as the report the screen shows. The engine gives percentages; the report holds parts of one.
FinancialRatiosReport financialRatiosReport(
  Map<String, dynamic> answer, {
  required DateTime startDate,
  required DateTime endDate,
}) {
  double? ratio(String section, String name) {
    final value = (answer[section] as Map<String, dynamic>?)?[name];
    return value == null ? null : amountFromJson(value);
  }

  double? part(String section, String name) {
    final percentage = ratio(section, name);
    return percentage == null ? null : percentage / 100.0;
  }

  final workingCapital =
      (answer['liquidity_ratios'] as Map<String, dynamic>?)?['working_capital'];
  return FinancialRatiosReport(
    reportDate: DateTime.now(),
    startDate: startDate,
    endDate: endDate,
    liquidity: LiquidityRatios(
      currentRatio: ratio('liquidity_ratios', 'current_ratio'),
      quickRatio: ratio('liquidity_ratios', 'quick_ratio'),
      cashRatio: ratio('liquidity_ratios', 'cash_ratio'),
      workingCapital: workingCapital == null
          ? null
          : ExactAmount.fromJson(workingCapital),
    ),
    solvency: SolvencyRatios(
      debtToEquityRatio: ratio('leverage_ratios', 'debt_to_equity'),
      debtToAssetRatio: ratio('leverage_ratios', 'debt_to_assets'),
      equityMultiplier: ratio('leverage_ratios', 'equity_multiplier'),
      timesInterestEarned: ratio('leverage_ratios', 'interest_coverage'),
    ),
    profitability: ProfitabilityRatios(
      grossProfitMargin: part('profitability_ratios', 'gross_margin'),
      operatingProfitMargin: part('profitability_ratios', 'operating_margin'),
      netProfitMargin: part('profitability_ratios', 'net_margin'),
      returnOnAssets: part('profitability_ratios', 'roa'),
      returnOnEquity: part('profitability_ratios', 'roe'),
    ),
    efficiency: EfficiencyRatios(
      inventoryTurnover: ratio('efficiency_ratios', 'inventory_turnover'),
      accountsReceivableTurnover: ratio('efficiency_ratios', 'ar_turnover'),
      accountsPayableTurnover: ratio('efficiency_ratios', 'ap_turnover'),
      assetTurnover: ratio('efficiency_ratios', 'asset_turnover'),
      daySalesOutstanding: ratio('efficiency_ratios', 'days_sales_outstanding'),
    ),
    marketValue: MarketValueRatios(
      priceToEarningsRatio: ratio('valuation_ratios', 'pe_ratio'),
    ),
  );
}
