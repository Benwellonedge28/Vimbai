import 'dart:convert';

import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:http/http.dart' as http;
import 'package:http/testing.dart';

import 'package:vimbai_mobile_client/features/banking/data/currencies.dart';
import 'package:vimbai_mobile_client/features/banking/presentation/change_book_money_page.dart';

/// A Book may change its money at any time, and the person is told that nothing recorded changes.
void main() {
  final sent = <Object?>[];

  Future<void> open(WidgetTester tester, {int status = 200}) async {
    sent.clear();
    final service = CurrencyService.fresh();
    service.useClient(
      MockClient((request) async {
        if (request.url.path.endsWith('/currencies/catalogue')) {
          return http.Response(
            jsonEncode({
              'currencies': [
                {'code': 'USD', 'name': 'US Dollar'},
                {'code': 'ZWG', 'name': 'Zimbabwe Gold'},
              ],
            }),
            200,
          );
        }
        if (request.method == 'GET') {
          return http.Response('{"currency":"USD","changes":[]}', 200);
        }
        sent.add(jsonDecode(request.body));
        return status == 200
            ? http.Response(
                jsonEncode({
                  'currency': 'ZWG',
                  'changes': [
                    {
                      'from_currency': 'USD',
                      'to_currency': 'ZWG',
                      'exchange_rate': '26.512345678901234567',
                      'changed_at': '2026-12-27',
                    },
                  ],
                }),
                200,
              )
            : http.Response('{"error":"Give exchange_rate."}', status);
      }),
    );
    await tester.pumpWidget(
      MaterialApp(home: ChangeBookMoneyPage(service: service)),
    );
    await tester.pumpAndSettle();
    await tester.tap(find.text('Choose the new money'));
    await tester.pumpAndSettle();
    expect(find.text('USD · US Dollar'), findsNothing);
    await tester.tap(find.text('ZWG · Zimbabwe Gold'));
    await tester.pumpAndSettle();
  }

  final change = find.text('Keep this Book in ZWG from now on');

  testWidgets('the rate is sent as typed and the change is shown', (
    tester,
  ) async {
    await open(tester);
    expect(find.textContaining('stays exactly as it was'), findsOneWidget);
    await tester.enterText(find.byType(TextField), '26.512345678901234567');
    await tester.tap(change);
    await tester.pumpAndSettle();
    expect(sent, [
      {'currency': 'ZWG', 'exchange_rate': '26.512345678901234567'},
    ]);
    expect(find.text('This Book keeps ZWG.'), findsOneWidget);
    expect(find.textContaining('26.512345678901234567 ZWG'), findsOneWidget);
  });

  testWidgets('the rate can be said the other way round', (tester) async {
    await open(tester);
    expect(find.text('How many ZWG is 1 USD?'), findsOneWidget);
    await tester.tap(find.text('Say how many USD is 1 ZWG instead'));
    await tester.pumpAndSettle();
    expect(find.text('How many USD is 1 ZWG?'), findsOneWidget);
    await tester.enterText(find.byType(TextField), '0.04');
    await tester.tap(change);
    await tester.pumpAndSettle();
    expect(sent, [
      {'currency': 'ZWG', 'old_units_for_one': '0.04'},
    ]);
  });

  testWidgets('a refusal is said and the old money stays', (tester) async {
    await open(tester, status: 400);
    await tester.enterText(find.byType(TextField), 'many');
    await tester.tap(change);
    await tester.pumpAndSettle();
    expect(sent, isEmpty);
    await tester.enterText(find.byType(TextField), '');
    await tester.tap(change);
    await tester.pumpAndSettle();
    expect(find.textContaining('Give exchange_rate.'), findsOneWidget);
    expect(find.text('This Book keeps USD.'), findsOneWidget);
  });
}
