import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:simian_api/simian_api.dart';

import '../../../core/api/simian_client.dart';

/// Reads the public photo credits (`GET /credits`, FR-52). Not cached.
class CreditsRepository {
  CreditsRepository(this._api);

  final DefaultApi _api;

  Future<CreditPage> page([String? cursor]) async {
    final response = await _api.listCredits(cursor: cursor);
    final data = response.data;
    if (data == null) throw StateError('Empty credits response');
    return data;
  }
}

final creditsRepositoryProvider = Provider<CreditsRepository>(
  (ref) => CreditsRepository(ref.watch(defaultApiProvider)),
);
