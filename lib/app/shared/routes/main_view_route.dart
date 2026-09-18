import 'package:flutter/material.dart';
import 'package:openlogic_studio/app/shared/routes/routes_config.dart';
import 'package:openlogic_studio/app/views/main/main_view.dart';

class MainViewRoute extends RouteConfig {

  static const String getPath = "/main_view";

  const MainViewRoute() : super("Editor", getPath);

  MaterialPageRoute<dynamic> get materialPage => route(null, MainView());

}
