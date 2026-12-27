// A day in other calendars.
//
// The page shows what the engine answers, says which days can still differ, and asks for a day the way another calendar writes it.
import 'dart:convert';

import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:http/http.dart' as http;
import 'package:http/testing.dart';
import 'package:vimbai_mobile_client/features/other_calendars/data/other_calendars.dart';
import 'package:vimbai_mobile_client/features/other_calendars/presentation/other_calendars_page.dart';

const Map<String, dynamic> _all = {
  'calendars': [
    {
      'calendar': 'ethiopian',
      'name': 'Ethiopian',
      'months': ['Meskerem', 'Tikimt'],
      'can_differ': false,
    },
    {
      'calendar': 'japanese',
      'name': 'Japanese',
      'months': ['January', 'February'],
      'can_differ': false,
    },
  ],
};

const Map<String, dynamic> _day = {
  'date': '2026-12-27',
  'weekday': 'Sunday',
  'calendars': [
    {'name': 'Ethiopian', 'written': '18 Tahsas 2019', 'can_differ': false},
    {'name': 'Islamic', 'written': '17 Rajab 1448', 'can_differ': true},
    {'name': 'Umm al-Qura', 'written': null, 'can_differ': true},
  ],
};

void main() {
  late List<Uri> asked;

  Future<void> open(WidgetTester tester, {String? refusal}) async {
    asked = [];
    tester.view.physicalSize = const Size(1000, 2400);
    tester.view.devicePixelRatio = 1;
    addTearDown(tester.view.reset);
    final client = MockClient((request) async {
      asked.add(request.url);
      if (!request.url.path.endsWith('/day')) {
        return http.Response(jsonEncode(_all), 200);
      }
      if (refusal != null && request.url.hasQuery) {
        return http.Response(jsonEncode({'detail': refusal}), 422);
      }
      return http.Response(jsonEncode(_day), 200);
    });
    await tester.pumpWidget(
      MaterialApp(
        home: OtherCalendarsPage(
          service: OtherCalendarsService(client: client),
        ),
      ),
    );
    await tester.pumpAndSettle();
  }

  Future<void> choose(WidgetTester tester, String box, String to) async {
    await tester.tap(find.text(box).last);
    await tester.pumpAndSettle();
    await tester.tap(find.text(to).last);
    await tester.pumpAndSettle();
  }

  testWidgets('today is shown in every calendar', (tester) async {
    await open(tester);
    expect(find.text('Sunday, 27 December 2026'), findsOneWidget);
    expect(find.text('18 Tahsas 2019'), findsOneWidget);
    expect(
      find.text('Islamic. It can be a day or two earlier or later.'),
      findsOneWidget,
    );
    expect(find.text('Not known for this day'), findsOneWidget);
    expect(find.text('Umm al-Qura'), findsOneWidget);
  });

  testWidgets('a day of another calendar is asked for', (tester) async {
    await open(tester);
    await choose(tester, 'Calendar', 'Ethiopian');
    final find_ = find.widgetWithText(FilledButton, 'Find it');
    expect(tester.widget<FilledButton>(find_).onPressed, isNull);
    await choose(tester, 'Meskerem', 'Tikimt');
    await tester.enterText(find.widgetWithText(TextField, 'Day'), '3');
    await tester.enterText(find.widgetWithText(TextField, 'Year'), '2020');
    await tester.pumpAndSettle();
    await tester.tap(find_);
    await tester.pumpAndSettle();
    expect(asked.last.queryParameters, {
      'calendar': 'ethiopian',
      'year': '2020',
      'month': '2',
      'day': '3',
    });

    await choose(tester, 'Ethiopian', 'Japanese');
    await choose(tester, 'Reiwa', 'Heisei');
    await tester.tap(find_);
    await tester.pumpAndSettle();
    expect(asked.last.queryParameters['era'], 'Heisei');
    expect(asked.last.queryParameters['month'], '1');
  });

  testWidgets('a refusal is said in the engine\'s own words', (tester) async {
    await open(tester, refusal: 'It has no such day.');
    await choose(tester, 'Calendar', 'Ethiopian');
    await tester.enterText(find.widgetWithText(TextField, 'Day'), '31');
    await tester.enterText(find.widgetWithText(TextField, 'Year'), '2020');
    await tester.pumpAndSettle();
    await tester.tap(find.widgetWithText(FilledButton, 'Find it'));
    await tester.pumpAndSettle();
    expect(find.textContaining('It has no such day.'), findsOneWidget);
  });
}
