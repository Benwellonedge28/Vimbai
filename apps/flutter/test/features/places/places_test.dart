// The countries a business is in.
//
// The page names nothing beforehand, sends the place that was tapped with the reason chosen, and shows a refusal in the engine's words.
import 'dart:convert';

import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:http/http.dart' as http;
import 'package:http/testing.dart';
import 'package:vimbai_mobile_client/features/places/data/places.dart';
import 'package:vimbai_mobile_client/features/places/presentation/places_page.dart';

void main() {
  late List<http.Request> sent;

  Future<void> open(WidgetTester tester, {String? refusal}) async {
    sent = [];
    var named = <Map<String, dynamic>>[];
    final client = MockClient((request) async {
      sent.add(request);
      if (request.url.path.endsWith('/jurisdictions')) {
        return http.Response(
          jsonEncode({
            'places': [
              {'code': 'ZA', 'name': 'South Africa'},
              {'code': 'ZW', 'name': 'Zimbabwe'},
            ],
            'reasons': ['incorporation', 'operations'],
          }),
          200,
        );
      }
      if (request.method == 'POST') {
        if (refusal != null) {
          return http.Response(jsonEncode({'error': refusal}), 422);
        }
        named = [
          {
            'id': 'p1',
            'reason': 'incorporation',
            'name': 'Zimbabwe',
            'code': 'ZW',
            'in_effect': true,
            'came_after': [
              {'name': 'Southern Rhodesia'},
            ],
          },
        ];
        return http.Response(jsonEncode(named.first), 200);
      }
      return http.Response(
        jsonEncode({
          'date': '2026-12-28',
          'places': named,
          'taxes_in_force': [],
        }),
        200,
      );
    });
    await tester.pumpWidget(
      MaterialApp(
        home: PlacesPage(service: PlacesService(client: client)),
      ),
    );
    await tester.pumpAndSettle();
  }

  Future<void> addZimbabwe(WidgetTester tester) async {
    await tester.tap(find.byType(DropdownButton<String>));
    await tester.pumpAndSettle();
    await tester.tap(find.text('Where it is registered').last);
    await tester.pumpAndSettle();
    await tester.enterText(find.byType(TextField), 'zim');
    await tester.pumpAndSettle();
    await tester.tap(find.text('Zimbabwe'));
    await tester.pumpAndSettle();
  }

  testWidgets('nothing is named until a country is tapped', (tester) async {
    await open(tester);
    expect(
      find.text('You have not said where your business is yet.'),
      findsOneWidget,
    );
    expect(sent.any((one) => one.method == 'POST'), isFalse);

    await addZimbabwe(tester);
    final posted = sent.lastWhere((one) => one.method == 'POST');
    expect(jsonDecode(posted.body), {'reason': 'incorporation', 'code': 'ZW'});
    expect(
      find.text('Where it is registered. Before it: Southern Rhodesia'),
      findsOneWidget,
    );
  });

  testWidgets('a refusal is said in the engine\'s own words', (tester) async {
    await open(tester, refusal: 'No place has the letters ZW.');
    await addZimbabwe(tester);
    expect(find.textContaining('No place has the letters ZW.'), findsOneWidget);
    expect(
      find.text('You have not said where your business is yet.'),
      findsOneWidget,
    );
  });

  test('every reason reads as words', () {
    expect(reasonWords('data_location'), 'Where its records are kept');
    expect(reasonWords('something_new'), 'something new');
  });
}
