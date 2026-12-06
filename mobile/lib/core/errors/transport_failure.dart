import 'dart:io';

import 'package:dio/dio.dart';

/// `true` when [e] means no response arrived (no signal, DNS, timeout),
/// as opposed to an HTTP error response from a reachable backend.
bool isTransportFailure(DioException e) => switch (e.type) {
  DioExceptionType.connectionTimeout ||
  DioExceptionType.sendTimeout ||
  DioExceptionType.receiveTimeout ||
  DioExceptionType.connectionError => true,
  DioExceptionType.unknown => e.response == null && e.error is IOException,
  DioExceptionType.badResponse ||
  DioExceptionType.transformTimeout ||
  DioExceptionType.badCertificate ||
  DioExceptionType.cancel => false,
};
