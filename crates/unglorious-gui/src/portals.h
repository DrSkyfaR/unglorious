// A guard with a name, because the build includes this file from two places.
#ifndef UNGLORIOUS_PORTALS_H
#define UNGLORIOUS_PORTALS_H

#include <QtCore/QtEnvironmentVariables>

// Has to run before the application is made. The dialogs for files then come from
// the desktop: a program without widgets does not get them everywhere.
inline void usePortals()
{
    // The choice of the user comes first.
    if (!qEnvironmentVariableIsSet("QT_QPA_PLATFORMTHEME"))
        qputenv("QT_QPA_PLATFORMTHEME", "xdgdesktopportal");
    // Only seen in the dialogs that Qt draws if the desktop has none.
    if (!qEnvironmentVariableIsSet("QT_QUICK_CONTROLS_STYLE"))
        qputenv("QT_QUICK_CONTROLS_STYLE", "Fusion");
}

#endif
