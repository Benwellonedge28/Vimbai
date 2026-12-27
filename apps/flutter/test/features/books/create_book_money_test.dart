import 'dart:convert';

import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:http/http.dart' as http;
import 'package:http/testing.dart';

import 'package:vimbai_mobile_client/features/banking/data/currencies.dart';
import 'package:vimbai_mobile_client/features/books/presentation/create_book_wizard.dart';

/// A person opening a Book says which money it keeps. Until 2026-12-27 nobody was asked and every Book kept dollars.
void main() {
  CurrencyService answering(int status) {
    final service = CurrencyService.fresh();
    service.useClient(
      MockClient(
        (_) async => http.Response(
          jsonEncode({
            'currencies': [
              {'code': 'BGN', 'name': 'Bulgarian Lev', 'in_use': false},
              {'code': 'JPY', 'name': 'Japanese Yen', 'decimal_places': 0},
            ],
          }),
          status,
        ),
      ),
    );
    return service;
  }

  Future<void> toTheNameStep(WidgetTester tester, int status) async {
    await tester.pumpWidget(
      MaterialApp(home: CreateBookWizardPage(currencies: answering(status))),
    );
    await tester.tap(find.byIcon(Icons.add));
    await tester.pumpAndSettle();
    await tester.tap(find.text('Household'));
    await tester.pumpAndSettle();
    expect(find.text('Money this Book keeps: USD'), findsOneWidget);
    await tester.tap(find.text('Money this Book keeps: USD'));
    await tester.pumpAndSettle();
  }

  testWidgets('the money of a new Book is chosen from money in use', (
    tester,
  ) async {
    await toTheNameStep(tester, 200);
    expect(find.text('BGN · Bulgarian Lev'), findsNothing);
    await tester.tap(find.text('JPY · Japanese Yen'));
    await tester.pumpAndSettle();
    expect(find.text('Money this Book keeps: JPY'), findsOneWidget);
    expect(find.text('Japanese Yen, no decimal places'), findsOneWidget);
  });

  testWidgets('a list that cannot be read is said, and dollars stay shown', (
    tester,
  ) async {
    await toTheNameStep(tester, 503);
    expect(
      find.textContaining('The currencies could not be read'),
      findsOneWidget,
    );
    expect(find.text('Money this Book keeps: USD'), findsOneWidget);
  });
}
