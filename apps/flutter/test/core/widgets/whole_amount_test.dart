import 'package:flutter/material.dart';
import 'package:flutter/rendering.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:vimbai_mobile_client/core/api/amount.dart';
import 'package:vimbai_mobile_client/core/widgets/whole_amount.dart';
import 'package:vimbai_mobile_client/features/accounting/models/accounting_models.dart';
import 'package:vimbai_mobile_client/features/accounting/presentation/journal_entry_detail_page.dart';
import 'package:vimbai_mobile_client/features/budgeting/models/finance_models.dart';
import 'package:vimbai_mobile_client/features/invoicing/data/invoicing_service.dart';
import 'package:vimbai_mobile_client/features/invoicing/presentation/customer_register_page.dart';

/// Forty digits before the point: no screen may shorten it, however narrow the phone.
const long = '1234567890123456789012345678901234567890.12';

class _OneCustomer implements InvoicingService {
  @override
  Future<List<InvoiceCustomer>> listCustomers() async => [
    InvoiceCustomer(id: 'row-a', customerId: 'a', name: 'Acme', email: ''),
  ];

  @override
  Future<List<Invoice>> listInvoices() async => [
    Invoice(
      invoiceNumber: 'INV-1',
      customerId: 'a',
      invoiceDate: '2026-11-01',
      dueDate: '2026-11-30',
      total: ExactAmount.parse(long),
      paid: ExactAmount.zero,
      status: 'issued',
      lines: const [],
    ),
  ];

  @override
  dynamic noSuchMethod(Invocation invocation) => super.noSuchMethod(invocation);
}

void _smallPhone(WidgetTester tester) {
  tester.view.physicalSize = const Size(320, 640);
  tester.view.devicePixelRatio = 1.0;
  addTearDown(tester.view.reset);
}

/// Every place [text] is written is inside the screen, with nothing cut from it. A row that runs off the edge also fails
/// the test by itself, because Flutter reports the overflow.
void _allThere(WidgetTester tester, Finder found) {
  expect(found, findsWidgets);
  for (final element in found.evaluate()) {
    final paragraph = tester.renderObject<RenderParagraph>(
      find.descendant(
        of: find.byWidget(element.widget),
        matching: find.byType(RichText),
      ),
    );
    final corner = paragraph.localToGlobal(Offset.zero);
    expect(corner.dx, greaterThanOrEqualTo(0));
    expect(corner.dx + paragraph.size.width, lessThanOrEqualTo(320));
    expect(paragraph.didExceedMaxLines, isFalse);
  }
}

void main() {
  testWidgets('a long amount wraps in a row and at the end of a list line', (
    tester,
  ) async {
    _smallPhone(tester);
    await tester.pumpWidget(
      const MaterialApp(
        home: Scaffold(
          body: Column(
            children: [
              Row(
                children: [
                  Expanded(child: Text('Owed to you')),
                  WholeAmount(child: Text(long)),
                ],
              ),
              ListTile(
                title: Text('Cash at bank'),
                trailing: WholeAmount(child: Text(long)),
              ),
            ],
          ),
        ),
      ),
    );
    _allThere(tester, find.text(long));
  });

  testWidgets('a short amount takes only its own room, at the right', (
    tester,
  ) async {
    _smallPhone(tester);
    await tester.pumpWidget(
      const MaterialApp(
        home: Scaffold(
          body: Row(
            children: [
              Expanded(child: Text('Owed to you')),
              WholeAmount(child: Text('5.00')),
            ],
          ),
        ),
      ),
    );
    expect(tester.getTopRight(find.text('5.00')).dx, 320);
    expect(tester.getSize(find.text('5.00')).width, lessThan(80));
  });

  testWidgets('a journal entry shows every digit of its lines and totals', (
    tester,
  ) async {
    _smallPhone(tester);
    await tester.pumpWidget(
      MaterialApp(
        home: JournalEntryDetailPage(
          entry: JournalEntry.fromJson(const {
            'id': 'e-1',
            'entry_date': '2026-11-15',
            'description': 'a very large sale',
            'reference_number': 'INV-1',
            'source_module': 'Manual',
            'status': 'posted',
            'lines': [
              {'account_number': '1000', 'debit': long, 'credit': '0'},
              {'account_number': '4000', 'debit': '0', 'credit': long},
            ],
          }),
        ),
      ),
    );
    await tester.pumpAndSettle();
    _allThere(tester, find.textContaining(long));
  });

  testWidgets('a customer who owes a long amount is shown owing all of it', (
    tester,
  ) async {
    _smallPhone(tester);
    await tester.pumpWidget(
      MaterialApp(home: CustomerRegisterPage(service: _OneCustomer())),
    );
    await tester.pumpAndSettle();
    _allThere(tester, find.textContaining(long));
  });

  test('a budget comparison and a figure per share keep every digit', () {
    final line = BudgetVarianceItem.fromJson(const {
      'budgeted_amount': long,
      'actual_amount': '0',
      'variance': '-$long',
    });
    expect(line.budgetedAmount.toDecimalString(), long);
    expect(line.variance.toDecimalString(), '-$long');
    final share = MarketValueRatios.fromJson(const {
      'earnings_per_share': long,
    });
    expect(share.earningsPerShare!.toDecimalString(), long);
  });
}
