// Where the business is.
//
// The page chooses nothing beforehand, offers the places with the time of this device first, and sends the one that was tapped.
import 'dart:convert';

import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:http/http.dart' as http;
import 'package:http/testing.dart';
import 'package:vimbai_mobile_client/features/time_zone/data/time_zone.dart';
import 'package:vimbai_mobile_client/features/time_zone/presentation/time_zone_page.dart';

Map<String, dynamic> _clock(String? zone, String time, int hours) => {
  'time_zone': zone,
  'date': '2026-12-27',
  'time': '$time:00',
  'ahead': '+0$hours:00',
  'ahead_seconds': hours * 3600,
};

void main() {
  late List<http.Request> sent;

  Future<void> open(WidgetTester tester, {String? refusal}) async {
    sent = [];
    var held = _clock(null, '10:00', 0);
    final client = MockClient((request) async {
      sent.add(request);
      if (request.url.path.endsWith('/time-zones')) {
        return http.Response(
          jsonEncode({
            'time_zones': [
              _clock('Africa/Harare', '12:00', 2),
              _clock('Africa/Maputo', '12:00', 2),
              _clock('Asia/Ho_Chi_Minh', '17:00', 7),
            ],
          }),
          200,
        );
      }
      if (request.method == 'POST') {
        if (refusal != null) {
          return http.Response(jsonEncode({'detail': refusal}), 422);
        }
        held = _clock('Africa/Harare', '12:00', 2);
      }
      return http.Response(jsonEncode(held), 200);
    });
    await tester.pumpWidget(
      MaterialApp(
        home: TimeZonePage(
          service: TimeZoneService(client: client),
          deviceAhead: const Duration(hours: 2),
        ),
      ),
    );
    await tester.pumpAndSettle();
  }

  testWidgets('nothing is chosen until a place is tapped', (tester) async {
    await open(tester);
    expect(find.text('You have not said where you are yet.'), findsOneWidget);
    expect(find.text('Africa/Maputo'), findsOneWidget);
    expect(find.text('Asia/Ho Chi Minh'), findsNothing);
    expect(find.byIcon(Icons.check), findsNothing);
    expect(sent.any((one) => one.method == 'POST'), isFalse);

    await tester.tap(find.text('Africa/Harare'));
    await tester.pumpAndSettle();
    expect(jsonDecode(sent.last.body), {'time_zone': 'Africa/Harare'});
    expect(find.text('It is 12:00 on 27 December 2026.'), findsOneWidget);
    expect(find.byIcon(Icons.check), findsOneWidget);
  });

  testWidgets('any place is found by a part of its name', (tester) async {
    await open(tester);
    await tester.enterText(find.byType(TextField), 'ho chi');
    await tester.pumpAndSettle();
    expect(find.text('Asia/Ho Chi Minh'), findsOneWidget);
    expect(find.text('Africa/Harare'), findsNothing);
    await tester.enterText(find.byType(TextField), 'atlantis');
    await tester.pumpAndSettle();
    expect(find.textContaining('None found.'), findsOneWidget);
  });

  testWidgets('a refusal is said in the engine\'s own words', (tester) async {
    await open(tester, refusal: 'There is no such time zone.');
    await tester.tap(find.text('Africa/Harare'));
    await tester.pumpAndSettle();
    expect(find.textContaining('There is no such time zone.'), findsOneWidget);
    expect(find.text('You have not said where you are yet.'), findsOneWidget);
  });
}
