import 'package:flutter/material.dart';
import 'package:openlogic_studio/app/shared/models/bool_ladder_item_model.dart';
import 'package:openlogic_studio/app/shared/widgets/no_contact/no_contact_model.dart';
import 'package:signals/signals_flutter.dart';

class NoContactWidget extends StatelessWidget {
  final int nodeId;
  final int rungId;

  const new({super.key, required this.nodeId, required this.rungId});

  Signal<NoContactModel> get model => Signal(NoContactModel(nodeId: nodeId, rungId: rungId));

  @override
  Widget build(BuildContext context) {

    model.value.setStatus(Status.off);

    return Text(
      model.value.type.symbol,
      style: TextStyle(
        color: model.value.color.color,
        fontSize: 25,
        fontWeight: FontWeight.normal,
      ),
    );
  }
}
