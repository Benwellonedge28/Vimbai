// Sales paid over several months.
//
// The list shows each sale from the engine, a new sale sends what was typed and nothing left empty, one sale shows each instalment
// with the engine's own amounts and whether it is due, and a refusal is shown in the engine's own words.
import 'dart:convert';

import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:http/http.dart' as http;
import 'package:http/testing.dart';
import 'package:vimbai_mobile_client/features/sale_terms/data/sale_terms.dart';
import 'package:vimbai_mobile_client/features/sale_terms/presentation/sale_terms_page.dart';

const _terms = {
  'revision': 1,
  'from': '2026-12-01',
  'recorded_on': '2026-12-29',
  'customer': 'Chipo Moyo',
  'description': 'a delivery van',
  'price': '6000.00',
  'currency': 'USD',
  'instalments': 3,
  'every_months': 1,
  'first_due': '2027-01-31',
  'governing_law': {'place': 'iso:zw', 'name': 'Zimbabwe'},
};

const _one = {
  'number': 'S-1',
  'date': '2027-02-15',
  'terms': _terms,
  'schedule': [
    {'number': 1, 'due': '2027-01-31', 'amount': '2000.00', 'state': 'due'},
    {
      'number': 2,
      'due': '2027-02-28',
      'amount': '2000.00',
      'state': 'not yet due',
    },
    {
      'number': 3,
      'due': '2027-03-31',
      'amount': '2000.00',
      'state': 'not yet due',
    },
  ],
  'due_so_far': '2000.00',
  'still_to_fall_due': '4000.00',
  'revisions': [_terms],
  'note': 'This says what is due under the terms, not what was paid.',
};

void main() {
  late List<http.Request> sent;

  SaleTermsService service({String? refuse}) {
    sent = [];
    return SaleTermsService(
      client: MockClient((request) async {
        sent.add(request);
        if (request.method == 'POST') {
          if (refuse != null) {
            return http.Response(jsonEncode({'detail': refuse}), 422);
          }
          return http.Response(jsonEncode(_one), 200);
        }
        if (request.url.queryParameters.containsKey('number')) {
          return http.Response(jsonEncode(_one), 200);
        }
        return http.Response(
          jsonEncode({
            'sales': [
              {..._terms, 'number': 'S-1'},
            ],
          }),
          200,
        );
      }),
    );
  }

  Future<void> tall(WidgetTester tester) async {
    tester.view.physicalSize = const Size(800, 2400);
    tester.view.devicePixelRatio = 1;
    addTearDown(tester.view.reset);
  }

  testWidgets('the list shows each sale with its price written out', (
    tester,
  ) async {
    await tall(tester);
    await tester.pumpWidget(
      MaterialApp(home: SaleTermsPage(service: service())),
    );
    await tester.pumpAndSettle();
    expect(find.text('S-1: a delivery van'), findsOneWidget);
    expect(
      find.text('Chipo Moyo, USD\u00A06,000.00 in 3 instalments'),
      findsOneWidget,
    );
  });

  testWidgets('a new sale sends what was typed and leaves out empty fields', (
    tester,
  ) async {
    await tall(tester);
    final held = service();
    await tester.pumpWidget(MaterialApp(home: SaleTermsPage(service: held)));
    await tester.pumpAndSettle();
    await tester.enterText(find.byKey(const Key('sale-number')), 'S-2');
    await tester.enterText(find.byKey(const Key('sale-customer')), 'Tariro');
    await tester.enterText(find.byKey(const Key('sale-price')), '900');
    await tester.tap(find.byKey(const Key('sale-record')));
    await tester.pumpAndSettle();
    final posted = sent.firstWhere((one) => one.method == 'POST');
    expect(jsonDecode(posted.body), {
      'number': 'S-2',
      'customer': 'Tariro',
      'price': '900',
      'every_months': '1',
    });
  });

  testWidgets('one sale shows each instalment, what is due, and its law', (
    tester,
  ) async {
    await tall(tester);
    await tester.pumpWidget(
      MaterialApp(
        home: SalePage(number: 'S-1', service: service()),
      ),
    );
    await tester.pumpAndSettle();
    expect(find.byKey(const Key('instalment-3')), findsOneWidget);
    expect(find.text('Due on 2027-01-31'), findsOneWidget);
    expect(find.text('Falls due on 2027-02-28'), findsOneWidget);
    expect(
      find.text(
        'Due so far: USD\u00A02,000.00. Still to fall due: USD\u00A04,000.00.',
      ),
      findsOneWidget,
    );
    expect(
      find.textContaining('Governed by the law of Zimbabwe'),
      findsOneWidget,
    );
    expect(sent.single.url.queryParameters['number'], 'S-1');
  });

  testWidgets('a refused change is shown in the engine\'s own words', (
    tester,
  ) async {
    await tall(tester);
    await tester.pumpWidget(
      MaterialApp(
        home: SalePage(
          number: 'S-1',
          service: service(refuse: 'A price is more than nothing.'),
        ),
      ),
    );
    await tester.pumpAndSettle();
    await tester.enterText(find.byKey(const Key('sale-change-price')), '0');
    await tester.tap(find.byKey(const Key('sale-change')));
    await tester.pumpAndSettle();
    expect(find.textContaining('A price is more than nothing'), findsOneWidget);
    expect(jsonDecode(sent.last.body), {
      'number': 'S-1',
      'price': '0',
      'reshape': 'spread',
    });
  });

  testWidgets('a new plan for the rest sends its instalments and first day', (
    tester,
  ) async {
    await tall(tester);
    await tester.pumpWidget(
      MaterialApp(
        home: SalePage(number: 'S-1', service: service()),
      ),
    );
    await tester.pumpAndSettle();
    expect(find.byKey(const Key('sale-change-instalments')), findsNothing);
    await tester.tap(find.byKey(const Key('sale-reshape-new_plan')));
    await tester.pumpAndSettle();
    await tester.enterText(
      find.byKey(const Key('sale-change-from')),
      '2027-05-01',
    );
    await tester.enterText(find.byKey(const Key('sale-change-price')), '5400');
    await tester.enterText(
      find.byKey(const Key('sale-change-instalments')),
      '2',
    );
    await tester.enterText(
      find.byKey(const Key('sale-change-first-due')),
      '2027-05-31',
    );
    await tester.tap(find.byKey(const Key('sale-change')));
    await tester.pumpAndSettle();
    expect(jsonDecode(sent.firstWhere((one) => one.method == 'POST').body), {
      'number': 'S-1',
      'from': '2027-05-01',
      'price': '5400',
      'reshape': 'new_plan',
      'instalments': '2',
      'first_due': '2027-05-31',
    });
  });
}
