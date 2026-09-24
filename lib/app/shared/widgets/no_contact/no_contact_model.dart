import 'package:openlogic_studio/app/shared/models/bool_ladder_item_model.dart';

class NoContactModel extends BoolLadderItemModel<BoolLadderItemInput> {
  new({required super.nodeId, required super.rungId}):super(type: BoolLadderItemInput.noContact);
  
}