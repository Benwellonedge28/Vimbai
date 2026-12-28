// Working days and holidays.
//
// The page fills in nothing beforehand, sends what was chosen, and shows the days the engine worked out.
import 'dart:convert';

import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:http/http.dart' as http;
import 'package:http/testing.dart';
import 'package:vimbai_mobile_client/features/other_calendars/data/other_calendars.dart';
import 'package:vimbai_mobile_client/features/working_days/data/working_days.dart';
import 'package:vimbai_mobile_client/features/working_days/presentation/working_days_page.dart';

Map<String, dynamic> _held({
  List<String>? week,
  int year = 2026,
  bool full = false,
}) => {
  'week': week,
  'weeks': <Object>[],
  'year': year,
  'holidays': [
    if (full)
      {
        'name': 'Independence Day',
        'date': '2027-04-19',
        'weekday': 'Monday',
        'moved_from': '2027-04-18',
      },
  ],
  'rules': [
    if (full) {'id': 'h1', 'name': 'Independence Day', 'date': ''},
  ],
  'open_days': [
    if (full) {'id': 'o1', 'name': '', 'date': '2027-04-24'},
  ],
};

void main() {
  late List<http.Request> sent;

  Future<void> open(
    WidgetTester tester,
    Map<String, dynamic> held, {
    String? refusal,
  }) async {
    sent = [];
    tester.view.physicalSize = const Size(1000, 2400);
    tester.view.devicePixelRatio = 1;
    addTearDown(tester.view.reset);
    final client = MockClient((request) async {
      sent.add(request);
      if (request.url.path.endsWith('/calendars')) {
        return http.Response(
          jsonEncode({
            'calendars': [
              {
                'calendar': 'umm_al_qura',
                'name': 'Umm al-Qura',
                'months': ['Muharram', 'Shawwal'],
                'can_differ': true,
              },
            ],
          }),
          200,
        );
      }
      if (request.method != 'GET' && refusal != null) {
        return http.Response(jsonEncode({'detail': refusal}), 422);
      }
      return http.Response(jsonEncode(held), 200);
    });
    await tester.pumpWidget(
      MaterialApp(
        home: WorkingDaysPage(
          service: WorkingDaysService(client: client),
          calendars: OtherCalendarsService(client: client),
          today: DateTime(2026, 12, 27),
        ),
      ),
    );
    await tester.pumpAndSettle();
  }

  Object? told() =>
      jsonDecode(sent.lastWhere((one) => one.method == 'POST').body);

  Future<void> choose(WidgetTester tester, String from, String to) async {
    await tester.tap(find.text(from).last);
    await tester.pumpAndSettle();
    await tester.tap(find.text(to).last);
    await tester.pumpAndSettle();
  }

  testWidgets('no day is chosen beforehand', (tester) async {
    await open(tester, _held());
    expect(
      find.text('You have not said yet which days you work.'),
      findsOneWidget,
    );
    expect(
      tester
          .widgetList<FilterChip>(find.byType(FilterChip))
          .any((one) => one.selected),
      isFalse,
    );
    await tester.tap(find.text('Sunday'));
    await tester.tap(find.text('Monday'));
    await tester.pumpAndSettle();
    await tester.tap(find.text('Keep these days'));
    await tester.pumpAndSettle();
    expect(told(), {
      'days': ['Monday', 'Sunday'],
      'from': '2026-12-27',
    });
  });

  testWidgets('holidays are shown on the day they are kept and taken away', (
    tester,
  ) async {
    await open(tester, _held(week: ['Monday'], year: 2027, full: true));
    expect(
      find.text('Monday, 19 April 2027, moved from 18 April 2027'),
      findsOneWidget,
    );
    expect(find.text('24 April 2027'), findsOneWidget);
    await tester.tap(find.byTooltip('Take Independence Day away'));
    await tester.pumpAndSettle();
    final gone = sent.singleWhere((one) => one.method == 'DELETE');
    expect(gone.url.path, endsWith('/working-days/h1'));
    await tester.tap(find.byTooltip('The next year'));
    await tester.pumpAndSettle();
    expect(sent.last.url.queryParameters['year'], '2027');
  });

  testWidgets('a holiday is the same date every year', (tester) async {
    await open(tester, _held(week: ['Monday']));
    await tester.tap(find.text('Add a holiday'));
    await tester.pumpAndSettle();
    await tester.enterText(
      find.widgetWithText(TextField, 'Its name'),
      'Christmas Day',
    );
    await tester.pumpAndSettle();
    await choose(tester, '27', '25');
    await choose(
      tester,
      'Nothing more happens',
      'From a Sunday it moves to the next working day',
    );
    await tester.tap(find.text('Add it'));
    await tester.pumpAndSettle();
    expect(told(), {
      'name': 'Christmas Day',
      'rule': 'each_year',
      'month': 12,
      'day': 25,
      'moved': 'from_sunday',
    });
  });

  testWidgets('a holiday is a weekday of a month, or follows Easter', (
    tester,
  ) async {
    await open(tester, _held(week: ['Monday']));
    await tester.tap(find.text('Add a holiday'));
    await tester.pumpAndSettle();
    await tester.enterText(
      find.widgetWithText(TextField, 'Its name'),
      'Defence Forces Day',
    );
    await choose(tester, 'The same date every year', 'A weekday of a month');
    await choose(tester, 'The first', 'The second');
    await choose(tester, 'December', 'August');
    await tester.enterText(
      find.widgetWithText(TextField, 'Days after it'),
      '1',
    );
    await tester.pumpAndSettle();
    await tester.tap(find.text('Add it'));
    await tester.pumpAndSettle();
    expect(told(), {
      'name': 'Defence Forces Day',
      'rule': 'weekday',
      'month': 8,
      'which': 'second',
      'weekday': 'Monday',
      'days_after': 1,
      'moved': 'never',
    });

    await tester.tap(find.text('Add a holiday'));
    await tester.pumpAndSettle();
    await tester.enterText(
      find.widgetWithText(TextField, 'Its name'),
      'Good Friday',
    );
    await choose(
      tester,
      'The same date every year',
      'So many days from Easter',
    );
    // without a number it cannot be added
    await tester.enterText(
      find.widgetWithText(TextField, 'Days after it'),
      'x',
    );
    await tester.pumpAndSettle();
    final add = find.widgetWithText(FilledButton, 'Add it');
    expect(tester.widget<FilledButton>(add).onPressed, isNull);
    await tester.enterText(
      find.widgetWithText(TextField, 'Days after it'),
      '-2',
    );
    await tester.pumpAndSettle();
    await tester.tap(add);
    await tester.pumpAndSettle();
    expect(told(), {
      'name': 'Good Friday',
      'rule': 'easter',
      'tradition': 'western',
      'days_after': -2,
      'moved': 'never',
    });
  });

  testWidgets('a holiday of another calendar is expected', (tester) async {
    final held = _held(week: ['Monday'], full: true);
    held['holidays'] = [
      {
        'name': 'Eid al-Fitr',
        'date': '2027-03-09',
        'weekday': 'Tuesday',
        'moved_from': null,
        'can_differ': true,
      },
    ];
    await open(tester, held);
    expect(find.text('Tuesday, 9 March 2027, expected'), findsOneWidget);
    expect(find.textContaining('Once it is announced'), findsOneWidget);

    await tester.tap(find.text('Add a holiday'));
    await tester.pumpAndSettle();
    await tester.enterText(
      find.widgetWithText(TextField, 'Its name'),
      'Eid al-Fitr',
    );
    await choose(
      tester,
      'The same date every year',
      'A day of another calendar, such as Eid',
    );
    await choose(tester, 'Muharram', 'Shawwal');
    await tester.tap(find.text('Add it'));
    await tester.pumpAndSettle();
    expect(told(), {
      'name': 'Eid al-Fitr',
      'rule': 'other_calendar',
      'calendar': 'umm_al_qura',
      'month': 2,
      'day': 1,
      'days_after': 0,
      'moved': 'never',
    });
  });

  testWidgets('a refusal is said in the engine\'s own words', (tester) async {
    await open(tester, _held(), refusal: 'Somebody else changed it.');
    await tester.tap(find.text('Friday'));
    await tester.pumpAndSettle();
    await tester.tap(find.text('Keep these days'));
    await tester.pumpAndSettle();
    expect(find.textContaining('Somebody else changed it.'), findsOneWidget);
    expect(find.text('Keep these days'), findsOneWidget);
  });
}
