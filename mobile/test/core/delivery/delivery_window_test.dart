import 'package:flutter_test/flutter_test.dart';
import 'package:intl/date_symbol_data_local.dart';
import 'package:simian/core/delivery/delivery_window.dart';

void main() {
  setUpAll(() async {
    await initializeDateFormatting();
  });

  // Inputs are built as local wall-clock times and passed as UTC instants,
  // so the expected local dates hold whatever the test machine's time zone.
  DateTime local(int year, int month, int day, int hour) =>
      DateTime(year, month, day, hour).toUtc();

  test('AC-3 a window within one month shows the month once', () {
    expect(
      formatDeliveryWindow(local(2026, 12, 8, 9), local(2026, 12, 9, 17), 'en'),
      'Tue 8 – Wed 9 Dec',
    );
  });

  test('AC-3 a window across months and years shows both months', () {
    expect(
      formatDeliveryWindow(local(2026, 12, 31, 9), local(2027, 1, 1, 17), 'en'),
      'Thu 31 Dec – Fri 1 Jan',
    );
  });

  test('AC-3 a window on a single day shows that day once', () {
    expect(
      formatDeliveryWindow(local(2026, 12, 8, 9), local(2026, 12, 8, 17), 'en'),
      'Tue 8 Dec',
    );
  });

  test('AC-3 UTC instants are shown as the dates of the device time zone', () {
    // Just after local midnight and just before the next local midnight:
    // in UTC these can fall on other calendar days, but the window must
    // show the local dates.
    final start = DateTime(2026, 12, 8, 0, 30).toUtc();
    final end = DateTime(2026, 12, 9, 23, 30).toUtc();
    expect(start.isUtc, isTrue);
    expect(formatDeliveryWindow(start, end, 'en'), 'Tue 8 – Wed 9 Dec');
  });

  test('AC-3 the window is formatted for the given locale', () {
    expect(
      formatDeliveryWindow(local(2026, 12, 8, 9), local(2026, 12, 9, 17), 'es'),
      'mar 8 – mié 9 dic',
    );
  });

  test('AC-3 delivered_at before out_for_delivery_at throws', () {
    expect(
      () => formatDeliveryWindow(
        local(2026, 12, 9, 17),
        local(2026, 12, 8, 9),
        'en',
      ),
      throwsArgumentError,
    );
  });
}
