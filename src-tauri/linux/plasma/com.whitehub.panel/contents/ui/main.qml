// WhiteHub panel widget for KDE Plasma 6. WhiteHub draws the battery strip itself and offers it on
// the session bus (com.whitehub.Panel, see src-tauri/src/platform/linux/panel.rs); this widget only
// shows the picture in the panel's text colour and opens WhiteHub when clicked.
import QtQuick
import QtQuick.Layouts
import QtQuick.Window
import org.kde.plasma.plasmoid
import org.kde.plasma.core as PlasmaCore
import org.kde.kirigami as Kirigami
import org.kde.plasma.workspace.dbus as DBus

PlasmoidItem {
    id: root

    readonly property string service: "com.whitehub.Panel"
    readonly property string objectPath: "/com/whitehub/Panel"
    readonly property string iface: "com.whitehub.Panel1"
    readonly property real ratio: Screen.devicePixelRatio
    property string picture: ""
    property int pictureWidth: 0
    property string details: ""
    // Registered with the running WhiteHub, which hides its tray icons meanwhile.
    property bool registered: false

    // In a panel, Plasma 6 shows this content only as the full representation.
    preferredRepresentation: fullRepresentation
    Plasmoid.backgroundHints: PlasmaCore.Types.NoBackground
    toolTipMainText: "WhiteHub"
    toolTipSubText: details

    // Arguments must be typed (new DBus.uint32(...)); with a "signature" field the module sends no
    // arguments at all. Reply values arrive as objects with a "value" member.
    function call(member, args, done) {
        DBus.SessionBus.asyncCall({ service: service, path: objectPath, iface: iface, member: member, arguments: args },
                                  reply => done(reply.values.map(v => v.value)),
                                  reply => console.warn("WhiteHub panel: " + member + " failed: " + (reply.error ? reply.error.message : "")));
    }

    // The widget is as high as the panel.
    onHeightChanged: render()
    Component.onDestruction: {
        if (registered) {
            call("Release", [], () => {});
        }
    }

    // Once per WhiteHub start: the service watcher may report it twice while loading.
    function connect() {
        if (registered) {
            return;
        }
        registered = true;
        call("Register", [], () => render());
    }

    function render() {
        const height = Math.round(root.height * ratio);
        if (height <= 0) {
            return;
        }
        call("Render", [new DBus.uint32(height), new DBus.double(ratio), new DBus.string(Kirigami.Theme.textColor.toString())], values => {
            picture = values[0];
            pictureWidth = values[1];
            details = values[3];
        });
    }

    function clear() {
        picture = "";
        pictureWidth = 0;
        details = "";
    }

    fullRepresentation: MouseArea {
        // One pixel while there is no picture: the panel gives no height to an empty item.
        Layout.minimumWidth: Math.max(1, root.pictureWidth / root.ratio)
        Layout.preferredWidth: Layout.minimumWidth
        Layout.maximumWidth: Layout.minimumWidth
        Layout.fillHeight: true
        onClicked: root.call("Activate", [], () => {})

        Image {
            anchors.fill: parent
            source: root.picture ? "file://" + root.picture : ""
            cache: false
            smooth: true
            fillMode: Image.PreserveAspectFit
        }
    }

    // Colours of the panel changed (Plasma style or colour scheme).
    Connections {
        target: Kirigami.Theme
        function onTextColorChanged() {
            root.render();
        }
    }

    // Signals of WhiteHub only (service, path and iface must all be set). The handler name is
    // "dbus" + the signal name.
    DBus.SignalWatcher {
        busType: DBus.BusType.Session
        service: root.service
        path: root.objectPath
        iface: root.iface

        function dbusChanged(revision) {
            root.render();
        }
    }

    // WhiteHub started (also when it is already running as the widget loads) or quit.
    DBus.DBusServiceWatcher {
        busType: DBus.BusType.Session
        watchedService: root.service
        onRegisteredChanged: {
            if (registered) {
                root.connect();
            } else {
                root.registered = false;
                root.clear();
            }
        }
        Component.onCompleted: {
            if (registered) {
                root.connect();
            }
        }
    }
}
