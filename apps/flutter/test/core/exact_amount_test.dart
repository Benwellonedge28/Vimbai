import 'package:flutter_test/flutter_test.dart';
import 'package:vimbai_mobile_client/core/api/amount.dart';

void main() {
  test('reads the shape the ledger stores', () {
    expect(ExactAmount.parse('250.000000').toString(), '250.00');
    expect(ExactAmount.parse('0.000001').toString(), '0.000001');
    expect(ExactAmount.parse('-3.5').toString(), '-3.50');
    expect(ExactAmount.parse('007').toString(), '7.00');
    expect(ExactAmount.parse('.5').toString(), '0.50');
  });

  test('refuses what a ledger would have to round', () {
    // rounding an amount on the way in is how a person's figure becomes somebody else's figure
    expect(ExactAmount.tryParse('1.0000001'), isNull);
    expect(ExactAmount.tryParse('1,000'), isNull);
    expect(ExactAmount.tryParse('1e9'), isNull);
    expect(ExactAmount.tryParse('abc'), isNull);
    expect(ExactAmount.tryParse(''), isNull);
    expect(ExactAmount.tryParse('1.0000000'), ExactAmount.parse('1'));
  });

  test('adds without losing a digit a double would lose', () {
    // 0.1 + 0.2 is the classic double failure; a ledger cannot have one
    final total = ExactAmount.parse('0.1') + ExactAmount.parse('0.2');
    expect(total, ExactAmount.parse('0.3'));
    expect(total.toLedgerString(), '0.300000');

    // a 30-digit figure: a double holds 15 significant digits and would round the tail away
    final huge = ExactAmount.parse('123456789012345678901234567890.123456');
    expect(huge.toLedgerString(), '123456789012345678901234567890.123456');
    expect(
      huge + ExactAmount.parse('0.000001'),
      ExactAmount.parse('123456789012345678901234567890.123457'),
    );
    expect(huge - huge, ExactAmount.zero);
  });

  test('a balanced pair balances exactly at any size', () {
    final debit = ExactAmount.parse('999999999999999999999999999999.999999');
    final credit =
        ExactAmount.parse('1000000000000000000000000000000') -
        ExactAmount.parse('0.000001');
    expect(debit, credit);
    expect(debit - credit, ExactAmount.zero);
  });

  test('one minor unit out is not balance, however big the amounts', () {
    final debit = ExactAmount.parse('1000000000000000000000000000000.000001');
    final credit = ExactAmount.parse('1000000000000000000000000000000.000000');
    expect(debit, isNot(credit));
    expect((debit - credit).toLedgerString(), '0.000001');
  });

  test('subtracts across zero and keeps the sign right', () {
    expect(
      ExactAmount.parse('3') - ExactAmount.parse('5'),
      ExactAmount.parse('-2'),
    );
    expect(
      ExactAmount.parse('5') - ExactAmount.parse('3'),
      ExactAmount.parse('2'),
    );
    expect(
      ExactAmount.parse('-3') - ExactAmount.parse('-5'),
      ExactAmount.parse('2'),
    );
    expect(ExactAmount.parse('-3') + ExactAmount.parse('3'), ExactAmount.zero);
    expect(ExactAmount.parse('-3').compareTo(ExactAmount.parse('3')), -1);
    expect(ExactAmount.parse('3').compareTo(ExactAmount.parse('-3')), 1);
  });

  test('json keeps the digits in both directions', () {
    const json = '123456789012345678901234567890.123456';
    expect(exactAmountToJson(ExactAmount.parse(json)), json);
    expect(exactAmountFromJson(json), ExactAmount.parse(json));
    expect(exactAmountFromJson(25.5), ExactAmount.parse('25.5'));
    expect(exactAmountFromJson(null), ExactAmount.zero);
  });

  test('a whole number past nine trillion is read digit for digit', () {
    expect(
      ExactAmount.fromJson(9223372036854775807).toDecimalString(),
      '9223372036854775807.00',
    );
    expect(
      ExactAmount.fromJson(-9223372036854775807 - 1).toDecimalString(),
      '-9223372036854775808.00',
    );
    expect(
      ExactAmount.units(9300000000000).toDecimalString(),
      '9300000000000.00',
    );
  });

  test(
    'a figure with more than six places is carried, never shown as nothing',
    () {
      String read(Object value) =>
          ExactAmount.fromJson(value).toDecimalString();
      expect(read('0.3333333333'), '0.333333');
      expect(read('-12345678901234567890.9999995'), '-12345678901234567891.00');
      expect(read('1.0000005'), '1.00');
      expect(read('1.0000015'), '1.000002');
      expect(read(33.33333333333333), '33.333333');
      expect(read(0.1 + 0.2), '0.30');
      expect(read(1e21), '1000000000000000000000.00');
      expect(read(1e-7), '0.00');
      expect(read('1.2345678x'), 'unreadable');
    },
  );

  test('sums a hundred thousand lines exactly', () {
    final total = ExactAmount.sum(
      List.generate(100000, (_) => ExactAmount.parse('1234.567891')),
    );
    expect(total, ExactAmount.parse('123456789.100000'));
  });

  group('an amount that was sent and could not be read', () {
    final hundred = ExactAmount.parse('100');

    test('is never nothing', () {
      for (final sent in ['12,50', 'abc', '', true, double.nan, <int>[]]) {
        final read = ExactAmount.fromJson(sent);
        expect(read.isReadable, isFalse, reason: '$sent');
        expect(read.isZero, isFalse);
        expect(read.toString(), 'unreadable');
        expect(read.toLedgerString(), 'unreadable');
      }
      expect(ExactAmount.fromJson(null), ExactAmount.zero);
      expect(exactAmountFromJsonNullable(null), isNull);
    });

    test('makes every total it is part of unreadable as well', () {
      const unread = ExactAmount.unreadable;
      expect(ExactAmount.sum([hundred, unread, hundred]), unread);
      expect(hundred - unread, unread);
      expect(unread * hundred, unread);
      expect(ExactAmount.zero * unread, unread);
      expect(unread.negated(), unread);
      expect(unread.toDoubleLossy().isNaN, isTrue);
    });

    test('is not more or less than any figure, and lists still sort', () {
      const unread = ExactAmount.unreadable;
      for (final other in [hundred, ExactAmount.zero, hundred.negated()]) {
        expect(unread < other || unread > other, isFalse);
        expect(unread <= other || unread >= other, isFalse);
        expect(other < unread || other > unread, isFalse);
        expect(other <= unread || other >= unread, isFalse);
      }
      final sorted = [hundred, unread, hundred.negated()]..sort();
      expect(sorted, [unread, hundred.negated(), hundred]);
    });

    test('a ratio nobody could read is no ratio', () {
      expect(amountFromJson('abc'), isNull);
      expect(amountFromJson(null), isNull);
      expect(amountFromJson('NaN'), isNull);
      expect(amountFromJson('1.5'), 1.5);
      expect(amountFromJson(0), 0.0);
    });
  });

  test('millionths go in and come out however many there are', () {
    final long = ExactAmount.parse('-123456789012345678901234567890.123456');
    expect(ExactAmount.bigMicros(long.micros), long);
    expect(ExactAmount.bigMicros(BigInt.zero), ExactAmount.zero);
  });
}
