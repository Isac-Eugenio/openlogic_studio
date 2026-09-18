/*
------------------------------------
Arquivo: routes.dart
Descrição: Define todas as rotas do app, incluindo navegação com transições e rotas iniciais
Autor: Isac Eugenio
------------------------------------
*/

import 'package:flutter/material.dart';
import 'package:openlogic_studio/app/shared/routes/main_view_route.dart';
import 'package:openlogic_studio/app/shared/routes/not_found_route.dart';
import 'package:openlogic_studio/app/shared/routes/routes_config.dart';

class Routes {
  static MainViewRoute get mainViewRoute => MainViewRoute();
  static NotFoundRoute get notFoundRoute => NotFoundRoute();

  static String get initialRoute => mainViewRoute.path;

  static Route<dynamic> generateRoute(RouteSettings settings) {
    return switch (settings.name) {
      MainViewRoute.getPath => mainViewRoute.materialPage,
      _ => notFoundRoute.materialPage,
    };
  }

  static RouteConfig? fromPath(String? path) {
    return switch (path) {
      MainViewRoute.getPath => mainViewRoute,

      _ => null,
    };
  }
}
