import QtCore
import QtQuick.Dialogs
import Unglorious

FileDialog {
    // Without one of the desktop Qt draws a dialog itself.
    options: Desktop.fileDialogs ? 0 : FileDialog.DontUseNativeDialog
    currentFolder: StandardPaths.writableLocation(StandardPaths.DocumentsLocation)
}
