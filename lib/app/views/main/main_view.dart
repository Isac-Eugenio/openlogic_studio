import 'package:flutter/material.dart';
import 'package:signals/signals_flutter.dart';

// 1. Declare state globally or within a StatefulWidget / Controller
final lista = signal<List<String>>([]);

class MainView extends StatelessWidget {
  const MainView({super.key});

  @override
  Widget build(BuildContext context) {
    return Scaffold(
      body: Column(
        crossAxisAlignment: CrossAxisAlignment.start,
        children: [
          const SizedBox(height: 50),
          
          // Draggable Item
          Draggable<String>(
            data: 'serial_monitor',
            feedback: Material(
              elevation: 8,
              child: Container(
                width: 200,
                height: 50,
                color: Colors.grey,
                alignment: Alignment.center,
                child: const Text('Serial Monitor'),
              ),
            ),
            child: const SizedBox(
              width: 200,
              child: ListTile(title: Text('Serial Monitor')),
            ),
          ),

          const Divider(),

          // 2. Wrap DragTarget in Expanded to constrain ListView height
          Expanded(
            child: DragTarget<String>(
              onAcceptWithDetails: (details) {
                // 3. Trigger signal notification via re-assignment or .override
                lista.value = [...lista.value, "${details.data}_${lista.value.length + 1}"];
              },
              builder: (context, candidateData, rejectedData) {
                // 4. Listen to signal reactivity with watch()
                final currentList = lista.watch(context);

                return Container(
                  color: candidateData.isNotEmpty ? Colors.blue.shade50 : Colors.transparent,
                  child: ListView.builder(
                    itemCount: currentList.length,
                    itemBuilder: (context, index) {
                      return Padding(
                        padding: const EdgeInsets.all(8.0),
                        child: Material(
                          elevation: 4,
                          child: Container(
                            height: 50,
                            color: Colors.grey.shade300,
                            alignment: Alignment.center,
                            child: Text(currentList[index]),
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