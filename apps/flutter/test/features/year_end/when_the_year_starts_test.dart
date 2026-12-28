// When the Book's year starts.
//
// The page shows the engine's days, asks from when a change holds and what becomes of the months left over, and says the engine's own
// words when it refuses.
import 'dart:convert';

import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:http/http.dart' as http;
import 'package:http/testing.dart';
import 'package:vimbai_mobile_client/features/year_end/data/financial_year.dart';
import 'package:vimbai_mobile_client/features/year_end/presentation/when_the_year_starts_page.dart';

Map<String, dynamic> _year(String name, String first, String last) => {
  'year': name,
  'first_day': first,
  'last_day': last,
  'quarters': [
    {'first_day': first, 'last_day': last},
  ],
};

final _january = {
  'first_month': 1,
  'day': 1,
  'year': _year('2026', '2026-01-01', '2026-12-31'),
  'year_before': _year('2025', '2025-01-01', '2025-12-31'),
  'year_after': _year('2027', '2027-01-01', '2027-12-31'),
};

final _july = {
  'first_month': 7,
  'day': 1,
  'year': _year('2027', '2026-07-01', '2027-06-30'),
  'year_before': _year('2026', '2025-07-01', '2026-06-30'),
  'year_after': _year('2028', '2027-07-01', '2028-06-30'),
};

void main() {
  late List<Map<String, dynamic>> sent;

  Future<void> open(WidgetTester tester, {String? refusal}) async {
    sent = [];
    tester.view.physicalSize = const Size(1000, 2400);
    tester.view.devicePixelRatio = 1;
    addTearDown(tester.view.reset);
    final client = MockClient((request) async {
      if (request.method == 'GET') {
        expect(request.url.queryParameters['date'], '2026-12-27');
        return http.Response(jsonEncode(_january), 200);
      }
      sent.add(jsonDecode(request.body) as Map<String, dynamic>);
      return refusal == null
          ? http.Response(jsonEncode(_july), 200)
          : http.Response(jsonEncode({'detail': refusal}), 422);
    });
    await tester.pumpWidget(
      MaterialApp(
        home: WhenTheYearStartsPage(
          service: FinancialYearService(client: client),
          today: DateTime(2026, 12, 27),
        ),
      ),
    );
    await tester.pumpAndSettle();
  }

  Future<void> choose(WidgetTester tester, String month) async {
    await tester.tap(find.byType(DropdownButtonFormField<int>).first);
    await tester.pumpAndSettle();
    await tester.tap(find.text(month).last);
    await tester.pumpAndSettle();
  }

  testWidgets('a year that always started in July', (tester) async {
    await open(tester);
    expect(find.text('This year: 2026'), findsOneWidget);
    expect(find.text('Change it'), findsNothing);
    await choose(tester, 'July');
    await tester.tap(find.text('Change it'));
    await tester.pumpAndSettle();
    expect(sent, [
      {'first_month': 7, 'day': 1},
    ]);
    expect(find.text('This year: July 2026 to June 2027'), findsOneWidget);
  });

  testWidgets('a year may start on any day the month has', (tester) async {
    await open(tester);
    await choose(tester, 'April');
    await tester.tap(find.byType(DropdownButtonFormField<int>).last);
    await tester.pumpAndSettle();
    await tester.tap(find.text('6').last);
    await tester.pumpAndSettle();
    expect(find.textContaining('then starts on day 6 too'), findsOneWidget);
    await tester.tap(find.text('From 6 April 2026 on'));
    await tester.tap(find.text('Change it'));
    await tester.pumpAndSettle();
    expect(sent.single['first_month'], 4);
    expect(sent.single['day'], 6);
    expect(sent.single['starts'], '2026-04-06');
  });

  testWidgets('February offers 29 days', (tester) async {
    await open(tester);
    await choose(tester, 'February');
    final days = tester.widget<DropdownButton<int>>(
      find.byType(DropdownButton<int>).last,
    );
    expect(days.items!.length, 29);
  });

  test('a year is said in days when it does not start on the 1st', () {
    final year = FinancialYear(
      name: '2027',
      first: DateTime(2026, 4, 6),
      last: DateTime(2027, 4, 5),
    );
    expect(year.words, '6 April 2026 to 5 April 2027');
  });

  testWidgets('a change from a later month says what the months between are', (
    tester,
  ) async {
    await open(tester);
    await choose(tester, 'July');
    await tester.tap(find.text('From 1 July 2027 on'));
    await tester.pumpAndSettle();
    await tester.tap(find.text('belong to the year before'));
    await tester.pumpAndSettle();
    await tester.tap(find.text('Change it'));
    await tester.pumpAndSettle();
    expect(sent, [
      {
        'first_month': 7,
        'day': 1,
        'starts': '2027-07-01',
        'days_between': 'join_year_before',
      },
    ]);
  });

  testWidgets('a refusal is shown in the engine\'s words', (tester) async {
    await open(tester, refusal: 'The year 2026 was closed.');
    await choose(tester, 'April');
    await tester.tap(find.text('Change it'));
    await tester.pumpAndSettle();
    expect(find.text('The year 2026 was closed.'), findsOneWidget);
    expect(find.text('This year: 2026'), findsOneWidget);
  });

  test('a quarter starts where the engine says', () {
    final year = FinancialYear(
      name: '2027',
      first: DateTime(2026, 7),
      last: DateTime(2027, 6, 30),
      quarters: [
        (DateTime(2026, 7), DateTime(2026, 9, 30)),
        (DateTime(2026, 10), DateTime(2026, 12, 31)),
      ],
    );
    expect(year.quarterStart(DateTime(2026, 12, 27)), DateTime(2026, 10));
    expect(year.quarterStart(DateTime(2026, 9, 30)), DateTime(2026, 7));
  });
}
