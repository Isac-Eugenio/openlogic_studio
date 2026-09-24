import 'package:flutter/material.dart';

abstract interface class BoolLadderItemType {
  String get symbol;
  String get alias;
}

enum BoolLadderItemInput implements BoolLadderItemType {
  noContact('--| |--', 'normal open contact'),
  ncContact('--|/|--', 'normal closed contact'),
  negativeTransitionSensingContact(
    '--|N|--',
    'negative transition sensing contact',
  ),
  positiveTransitionSensingContact(
    '--|P|--',
    'positive transition sensing contact',
  );

  @override
  final String symbol;

  @override
  final String alias;

  const BoolLadderItemInput(this.symbol, this.alias);
}

enum BoolLadderItemOutput implements BoolLadderItemType {
  noCoil('--( )--', 'normal open coil'),
  ncCoil('--(/)--', 'normal closed coil');

  @override
  final String symbol;

  @override
  final String alias;

  const BoolLadderItemOutput(this.symbol, this.alias);
}

enum Status { on, off, error, def }

enum ColorStatus {
  on(Colors.green),
  off(Colors.grey),
  def(Colors.black),
  error(Colors.red);

  final Color color;

  const ColorStatus(this.color);
}

abstract class BoolLadderItemModel<T extends BoolLadderItemType> {
  final int nodeId;
  final int rungId;
  final T type;

  BoolLadderItemModel({
    required this.nodeId,
    required this.rungId,
    required this.type,
  });

Status _status = Status.def;

Status get status => _status;

ColorStatus get color {
  return switch (_status) {
    Status.on => ColorStatus.on,
    Status.off => ColorStatus.off,
    Status.error => ColorStatus.error,
    Status.def => ColorStatus.def,
  };
}

void setStatus(Status value) {
  _status = value;
}
}