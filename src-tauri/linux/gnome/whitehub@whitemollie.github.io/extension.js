// WhiteHub extension for GNOME Shell 46 and later. WhiteHub draws the battery strip itself and
// offers it on the session bus (com.whitehub.Panel, see src-tauri/src/platform/linux/panel.rs);
// this extension shows the picture in the top bar in the bar's text colour and opens WhiteHub when
// clicked.
import Clutter from 'gi://Clutter';
import Gio from 'gi://Gio';
import GLib from 'gi://GLib';
import GObject from 'gi://GObject';
import St from 'gi://St';
import * as Main from 'resource:///org/gnome/shell/ui/main.js';
import * as PanelMenu from 'resource:///org/gnome/shell/ui/panelMenu.js';
import {Extension} from 'resource:///org/gnome/shell/extensions/extension.js';

const SERVICE = 'com.whitehub.Panel';
const PATH = '/com/whitehub/Panel';
const IFACE = 'com.whitehub.Panel1';

const Strip = GObject.registerClass(
class Strip extends PanelMenu.Button {
    _init() {
        super._init(0.5, 'WhiteHub', true);
        this._picture = new St.Widget({y_align: Clutter.ActorAlign.CENTER});
        this.add_child(this._picture);
        this.visible = false;
        this._registered = false;
        this._cancellable = new Gio.Cancellable();

        this._signal = Gio.DBus.session.signal_subscribe(SERVICE, IFACE, 'Changed', PATH, null,
            Gio.DBusSignalFlags.NONE, () => this._render());
        this._watch = Gio.bus_watch_name(Gio.BusType.SESSION, SERVICE, Gio.BusNameWatcherFlags.NONE,
            () => this._connect(), () => this._lost());
        this.connect('style-changed', () => this._render());
        this.connect('notify::height', () => this._render());
    }

    _call(member, args, replyType, done) {
        Gio.DBus.session.call(SERVICE, PATH, IFACE, member, args, replyType ? new GLib.VariantType(replyType) : null,
            Gio.DBusCallFlags.NO_AUTO_START, -1, this._cancellable, (conn, res) => {
                try {
                    const reply = conn.call_finish(res);
                    done?.(reply.deepUnpack());
                } catch (e) {
                    if (!e.matches(Gio.IOErrorEnum, Gio.IOErrorEnum.CANCELLED))
                        console.warn(`WhiteHub: ${member} failed: ${e.message}`);
                }
            });
    }

    // Once per WhiteHub start; it hides its tray icons while the strip is shown here.
    _connect() {
        if (this._registered)
            return;
        this._registered = true;
        this._call('Register', null, null, () => this._render());
    }

    _lost() {
        this._registered = false;
        this.visible = false;
    }

    _render() {
        if (!this._registered || !this.get_stage())
            return;
        const scale = St.ThemeContext.get_for_stage(global.stage).scale_factor;
        const height = Math.round(Main.panel.height * scale);
        const c = this.get_theme_node().get_foreground_color();
        const hex = v => v.toString(16).padStart(2, '0');
        const fg = `#${hex(c.red)}${hex(c.green)}${hex(c.blue)}`;
        this._call('Render', new GLib.Variant('(uds)', [height, scale, fg]), '(suus)', ([path, w, h]) => {
            this.visible = w > 0;
            if (w === 0)
                return;
            // Sizes in the style sheet are logical pixels.
            const file = Gio.File.new_for_path(path).get_uri();
            this._picture.set_style(`width: ${w / scale}px; height: ${h / scale}px; ` +
                `background-image: url("${file}"); background-size: contain;`);
        });
    }

    vfunc_event(event) {
        if (event.type() === Clutter.EventType.BUTTON_RELEASE || event.type() === Clutter.EventType.TOUCH_END) {
            this._call('Activate', null, null);
            return Clutter.EVENT_STOP;
        }
        return Clutter.EVENT_PROPAGATE;
    }

    destroy() {
        this._cancellable.cancel();
        Gio.DBus.session.signal_unsubscribe(this._signal);
        Gio.bus_unwatch_name(this._watch);
        if (this._registered) {
            // Without a cancellable: the release must still be sent.
            Gio.DBus.session.call(SERVICE, PATH, IFACE, 'Release', null, null,
                Gio.DBusCallFlags.NO_AUTO_START, -1, null, null);
        }
        super.destroy();
    }
});

export default class WhiteHubExtension extends Extension {
    enable() {
        this._strip = new Strip();
        Main.panel.addToStatusArea(this.uuid, this._strip, 0, 'right');
    }

    disable() {
        this._strip?.destroy();
        this._strip = null;
    }
}
