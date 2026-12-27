// What comes back by itself.
//
// The form sends one balanced entry and its rhythm, nothing is sent before everything is said, and what waits can be posted, left out or
// stopped.
import 'dart:convert';

import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:http/http.dart' as http;
import 'package:http/testing.dart';
import 'package:vimbai_mobile_client/features/accounting/data/accounting_api_service.dart';
import 'package:vimbai_mobile_client/features/accounting/models/accounting_models.dart';
import 'package:vimbai_mobile_client/features/repeating_entries/data/repeating_entries.dart';
import 'package:vimbai_mobile_client/features/repeating_entries/presentation/repeating_entries_page.dart';

class _Ledger extends AccountingApiService {
  @override
  Future<List<Account>> getAllAccounts() async => [
    for (final (number, name, type) in [
      ('1010', 'Bank', 'asset'),
      ('6200', 'Rent and rates', 'expense'),
    ])
      Account(
        accountNumber: number,
        accountName: name,
        accountType: type,
        normalBalance: 'debit',
      ),
  ];
}

Map<String, dynamic> _rent({bool stopped = false}) => {
  'id': 'r1',
  'description': 'Rent',
  'unit': 'month',
  'every': 3,
  'lines': [
    {
      'account_number': '6200',
      'debit': '123456789012345678.500000',
      'credit': '0.000000',
    },
    {
      'account_number': '1010',
      'debit': '0.000000',
      'credit': '123456789012345678.500000',
    },
  ],
  'posted': 2,
  'stopped_at': stopped ? '2026-12-01' : '',
  'waiting': [
    if (!stopped) {'date': '2026-11-30', 'posts_on': '2026-11-27'},
  ],
  'next': stopped ? null : {'date': '2027-02-28', 'posts_on': '2027-02-26'},
};

void main() {
  late List<http.Request> sent;

  Future<void> open(
    WidgetTester tester, {
    List<Map<String, dynamic>> held = const [],
    Object? answer,
    DateTime? today,
  }) async {
    sent = [];
    tester.view.physicalSize = const Size(1000, 2400);
    tester.view.devicePixelRatio = 1;
    addTearDown(tester.view.reset);
    final client = MockClient((request) async {
      sent.add(request);
      return http.Response(
        jsonEncode(
          request.method == 'GET'
              ? {'entries': held}
              : answer ?? <String, dynamic>{},
        ),
        200,
      );
    });
    await tester.pumpWidget(
      MaterialApp(
        home: RepeatingEntriesPage(
          service: RepeatingEntriesService(client: client),
          ledger: _Ledger(),
          today: today ?? DateTime(2027, 2, 28),
        ),
      ),
    );
    await tester.pumpAndSettle();
  }

  http.Request told() => sent.lastWhere((one) => one.method == 'POST');

  Future<void> press(WidgetTester tester, String words) async {
    await tester.tap(find.text(words).last);
    await tester.pumpAndSettle();
  }

  testWidgets('the rent is sent as one balanced entry', (tester) async {
    await open(tester);
    expect(find.text('Nothing yet.'), findsOneWidget);
    await press(tester, 'Add one');
    expect(find.text('Say what it is for.'), findsOneWidget);
    await press(tester, 'Keep it');
    expect(sent.where((one) => one.method == 'POST'), isEmpty);

    await tester.enterText(find.byType(TextField).first, 'Rent');
    await tester.enterText(find.byType(TextField).last, '750.50');
    await tester.pumpAndSettle();
    expect(find.text('Choose both accounts.'), findsOneWidget);
    await tester.tap(find.text('Choose an account').first);
    await tester.pumpAndSettle();
    await press(tester, '6200 - Rent and rates');
    await press(tester, 'Choose an account');
    await press(tester, '1010 - Bank');
    await press(tester, 'Every month');
    await press(tester, 'Every three months');
    await press(tester, 'Always the last day of the month');
    await press(tester, 'Keep it');

    expect(told().url.path, endsWith('/accounting/repeating-entries'));
    expect(jsonDecode(told().body), {
      'description': 'Rent',
      'unit': 'month',
      'every': 3,
      'first_date': '2027-02-28',
      'last_day_of_month': true,
      'closed_day': 'keep',
      'lines': [
        {'account_number': '6200', 'debit': '750.50', 'credit': '0'},
        {'account_number': '1010', 'debit': '0', 'credit': '750.50'},
      ],
    });
  });

  testWidgets('one account cannot be both sides', (tester) async {
    await open(tester, today: DateTime(2027, 1, 15));
    await press(tester, 'Add one');
    await tester.enterText(find.byType(TextField).first, 'Rent');
    await tester.enterText(find.byType(TextField).last, '1');
    for (var side = 0; side < 2; side++) {
      await tester.tap(find.text('Choose an account').first);
      await tester.pumpAndSettle();
      await press(tester, '1010 - Bank');
    }
    expect(find.text('Choose two different accounts.'), findsOneWidget);
    // the 15th is not the end of a month, so nobody asks about it
    expect(find.text('Always the last day of the month'), findsNothing);
  });

  testWidgets('every digit is shown, and what is due can be posted', (
    tester,
  ) async {
    await open(
      tester,
      held: [_rent()],
      answer: {
        'posted': <Object>[],
        'waiting': [
          {
            'description': 'Rent',
            'date': '2026-11-30',
            'why': '2026-11 is closed.',
          },
        ],
        'more': false,
      },
    );
    expect(find.text('123456789012345678.50, every 3 months'), findsOneWidget);
    expect(find.text('Into Rent and rates, from Bank'), findsOneWidget);
    expect(find.text('Next on 26 February 2027'), findsOneWidget);
    expect(find.text('1 is due and not in the books yet.'), findsOneWidget);
    await press(tester, 'Post what is due');
    expect(told().url.path, endsWith('/repeating-entries/post'));
    expect(
      find.text(
        '0 entries were posted.\nRent of 2026-11-30: 2026-11 is closed.',
      ),
      findsOneWidget,
    );
  });

  testWidgets('one is left out by its own day', (tester) async {
    await open(tester, held: [_rent()]);
    await press(tester, 'Leave this one out');
    expect(told().url.path, endsWith('/repeating-entries/r1/skip'));
    expect(jsonDecode(told().body), {'date': '2026-11-30'});
    await press(tester, 'Leave the next one out');
    expect(jsonDecode(told().body), {'date': '2027-02-28'});
  });

  testWidgets('stopping is asked first', (tester) async {
    await open(tester, held: [_rent()]);
    await press(tester, 'Stop');
    await press(tester, 'Cancel');
    expect(sent.where((one) => one.method == 'POST'), isEmpty);
    await press(tester, 'Stop');
    await press(tester, 'Stop it');
    expect(told().url.path, endsWith('/repeating-entries/r1/stop'));
  });

  testWidgets('a stopped one is still shown', (tester) async {
    await open(tester, held: [_rent(stopped: true)]);
    expect(find.text('Stopped'), findsOneWidget);
    expect(find.text('2 in the books'), findsOneWidget);
    expect(find.text('Post what is due'), findsNothing);
  });
}
