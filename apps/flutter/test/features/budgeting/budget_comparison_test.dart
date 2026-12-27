import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:vimbai_mobile_client/core/api/amount.dart';
import 'package:vimbai_mobile_client/features/accounting/data/general_ledger.dart';
import 'package:vimbai_mobile_client/features/budgeting/data/budget_comparison.dart';
import 'package:vimbai_mobile_client/features/budgeting/data/finance_api_service.dart';
import 'package:vimbai_mobile_client/features/budgeting/models/finance_models.dart';
import 'package:vimbai_mobile_client/features/budgeting/presentation/budget_variance_report_page.dart';

BudgetItem line(
  String category,
  String account,
  String amount, {
  String type = 'expense',
}) => BudgetItem(
  category: category,
  accountNumber: account,
  budgetedAmount: ExactAmount.parse(amount),
  budgetType: type,
  createdAt: DateTime(2026, 11, 1),
  updatedAt: DateTime(2026, 11, 1),
);

final ledger = GeneralLedgerReport.fromJson(const {
  'accounts': [
    {
      'account_number': '6100',
      'account_type': 'expense',
      'activity': '520.000000',
    },
    {
      'account_number': '6200',
      'account_type': 'expense',
      'activity': '0.000000',
    },
    {
      'account_number': '4000',
      'account_type': 'revenue',
      'activity': '1200.000000',
    },
  ],
});

/// The page with an answer already in hand.
class _Answered extends FinanceApiService {
  _Answered(this.answer);
  final Map<String, dynamic> answer;

  @override
  Future<VarianceAnalysisResult> getBudgetVarianceAnalysis(
    String budgetId, {
    double tolerancePercentage = 5.0,
  }) async => VarianceAnalysisResult.fromJson(
    budgetId: budgetId,
    budgetName: 'November',
    json: answer,
  );
}

Future<void> show(WidgetTester tester, Map<String, dynamic> answer) async {
  await tester.pumpWidget(
    MaterialApp(
      home: BudgetVarianceReportPage(
        budgetId: 'b-1',
        budgetName: 'November',
        service: _Answered(answer),
      ),
    ),
  );
  await tester.pumpAndSettle();
}

void main() {
  test('each line is compared with what its account did', () {
    final lines = budgetComparison([
      line('Rent', '6100', '500'),
      line('Power', ' 6200 ', '60'),
    ], ledger);
    expect(lines[0]['actual'], '520.000000');
    expect(lines[0]['budget'], '500.000000');
    // an account that did nothing is a figure of nothing
    expect(lines[1]['actual'], '0.000000');
    expect(lines[1]['account_id'], '6200');
  });

  test('a line the ledger does not hold is sent without a figure', () {
    final lines = budgetComparison([
      line('Seed', '9999', '40'),
      line('Tools', '', '10'),
      line('Fuel', '', '20'),
    ], ledger);
    expect(lines.map((sent) => sent['actual']), [null, null, null]);
    expect(lines.map((sent) => sent['description']), ['Seed', 'Tools', 'Fuel']);
    expect(lines[1]['account_id'], '');
    expect(budgetComparison([line('Tools', '', '10')], null), hasLength(1));
  });

  test('two lines of one account share its one figure', () {
    final lines = budgetComparison([
      line('Office rent', '6100', '300.10'),
      line('Store rent', '6100', '200.20'),
    ], ledger);
    expect(lines.single['budget'], '500.300000');
    expect(lines.single['actual'], '520.000000');
    expect(lines.single['description'], 'Office rent, Store rent');
  });

  test('the chart says what is income, whatever the line was left as', () {
    final sales = budgetComparison([line('Sales', '4000', '1000')], ledger);
    expect(sales.single['budget_type'], 'revenue');
    final unknown = budgetComparison([
      line('Grants', '9999', '1', type: 'revenue'),
    ], ledger);
    expect(unknown.single['budget_type'], 'revenue');
  });

  testWidgets('a missing figure is named, and nothing is called fine', (
    tester,
  ) async {
    await show(tester, {
      'total_variance': null,
      'favorable_variance': null,
      'unfavorable_variance': null,
      'items_outside_tolerance': <dynamic>[],
      'missing_figures': ['Seed: actual'],
    });
    expect(find.text('The ledger has no figure for: Seed.'), findsOneWidget);
    expect(find.text('Not known'), findsNWidgets(3));
    expect(find.text('All items are within tolerance.'), findsNothing);
  });

  testWidgets('more income is green, more cost is red, and no budget says so', (
    tester,
  ) async {
    Map<String, dynamic> outside(String name, bool good, String? share) => {
      'account_id': '1',
      'description': name,
      'budget': '1000.00',
      'actual': '1200.00',
      'variance': '200.00',
      'variance_pct': share,
      'favorable': good,
    };
    await show(tester, {
      'total_variance': '0.00',
      'favorable_variance': '200.00',
      'unfavorable_variance': '200.00',
      'items_outside_tolerance': [
        outside('Sales', true, '20.00'),
        outside('Gifts', false, null),
      ],
      'missing_figures': <dynamic>[],
    });
    Color? colour(String text) =>
        tester.widget<Text>(find.text(text)).style?.color;
    expect(colour('200.00 (20.00%)'), Colors.green);
    expect(colour('200.00 (no budget)'), Colors.red);
  });

  testWidgets('a complete budget inside its limits says so', (tester) async {
    await show(tester, {
      'total_variance': '-1.00',
      'favorable_variance': '1.00',
      'unfavorable_variance': '0.00',
      'items_outside_tolerance': <dynamic>[],
      'missing_figures': <dynamic>[],
    });
    expect(find.text('All items are within tolerance.'), findsOneWidget);
    expect(find.text('-1.00'), findsOneWidget);
  });
}
