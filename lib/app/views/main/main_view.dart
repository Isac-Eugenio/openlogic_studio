import 'package:flutter/material.dart';
import 'package:openlogic_studio/app/shared/models/bool_ladder_item_model.dart';
import 'package:openlogic_studio/app/shared/widgets/nc_contact/nc_contact_widget.dart';
import 'package:openlogic_studio/app/shared/widgets/no_contact/no_contact_widget.dart';
import 'package:signals/signals_flutter.dart';

// Estado global
final lista = signal<List<BoolLadderItemModel>>([]);

class MainView extends StatelessWidget {
  const MainView({super.key});

  @override
  Widget build(BuildContext context) {
    final noContactWidget = NoContactWidget(
      nodeId: 0,
      rungId: lista.value.length,
    );

    final ncContactWidget = NcContactWidget(
      nodeId: 0,
      rungId: lista.value.length + 1,
    );

    return Scaffold(
      body: Column(
        crossAxisAlignment: CrossAxisAlignment.start,
        children: [
          const SizedBox(height: 50),

          // No Contact
          Draggable<BoolLadderItemModel>(
            data: noContactWidget.model.value,
            feedback: Material(
              elevation: 8,
              child: Container(
                width: 200,
                height: 50,
                color: Colors.grey,
                alignment: Alignment.center,
                child: noContactWidget,
              ),
            ),
            child: SizedBox(
              width: 200,
              height: 50,
              child: Center(
                child: noContactWidget
                ),
              ),
            ),

          // NC Contact
          Draggable<BoolLadderItemModel>(
            data: ncContactWidget.model.value,
            feedback: Material(
              elevation: 8,
              child: Container(
                width: 200,
                height: 50,
                color: Colors.grey,
                alignment: Alignment.center,
                child: ncContactWidget,
              ),
            ),
            child: SizedBox(
              width: 200,
              height: 50,
              child: Center(
                child: ncContactWidget
                ),
              ),
            ),

          const Divider(),

          // Área onde os itens são soltos
          Expanded(
            child: DragTarget<BoolLadderItemModel>(
              onAcceptWithDetails: (details) {
                lista.value = [
                  ...lista.value,
                  details.data,
                ];
              },
              builder: (
                context,
                candidateData,
                rejectedData,
              ) {
                final currentList = lista.value;

                return Container(
                  color: candidateData.isNotEmpty
                      ? Colors.blue.shade50
                      : Colors.transparent,
                  child: ListView.builder(
                    itemCount: currentList.length,
                    itemBuilder: (context, index) {
                      final item = currentList[index];

                      return Padding(
                        padding: const EdgeInsets.all(8.0),
                        child: Material(
                          elevation: 4,
                          child: Container(
                            height: 50,
                            color: Colors.grey.shade300,
                            alignment: Alignment.center,
                            child: Text(
                              item.type.symbol,
                              style: TextStyle(
                                color: item.color.color,
                                fontSize: 30,
                                fontWeight: FontWeight.bold,
                              ),
                            ),
                          ),
                        ),
                      );
                    },
                  ),
                );
              },
            ),
          ),
        ],
      ),
    );
  }
}