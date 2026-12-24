import Clutter from 'gi://Clutter';
import Gio from 'gi://Gio';
import GLib from 'gi://GLib';
import St from 'gi://St';
import {Extension} from 'resource:///org/gnome/shell/extensions/extension.js';
import * as Main from 'resource:///org/gnome/shell/ui/main.js';
import * as PanelMenu from 'resource:///org/gnome/shell/ui/panelMenu.js';
import * as PopupMenu from 'resource:///org/gnome/shell/ui/popupMenu.js';

const BIN = '/home/rodrigo/.local/bin/openmidea';

function spawn(argv) {
    try {
        Gio.Subprocess.new(argv, Gio.SubprocessFlags.NONE);
    } catch (_e) {
        // Ignore if widget binary is not installed yet
    }
}

export default class MideaHudTrayExtension extends Extension {
    enable() {
        this._indicator = new PanelMenu.Button(0.0, this.metadata.name, false);

        const box = new St.BoxLayout({
            orientation: Clutter.Orientation.HORIZONTAL,
            y_align: Clutter.ActorAlign.CENTER,
            style: 'spacing: 4px;',
        });
        const icon = new St.Icon({
            gicon: Gio.icon_new_for_string(`${this.path}/openmidea-symbolic.svg`),
            style_class: 'system-status-icon',
        });
        this._label = new St.Label({
            text: '--',
            y_align: Clutter.ActorAlign.CENTER,
            style: 'font-feature-settings: "tnum"; font-size: 12px; font-weight: 600;',
        });
        box.add_child(icon);
        box.add_child(this._label);
        this._indicator.add_child(box);

        this._indicator.connect('button-press-event', (_actor, event) => {
            if (event.get_button() === 1) {
                spawn([BIN, '--toggle']);
                return Clutter.EVENT_STOP;
            }
            return Clutter.EVENT_PROPAGATE;
        });

        const itemToggle = new PopupMenu.PopupMenuItem('Mostrar / Ocultar Control');
        itemToggle.connect('activate', () => spawn([BIN, '--toggle']));
        this._indicator.menu.addMenuItem(itemToggle);

        const itemSettings = new PopupMenu.PopupMenuItem('Abrir Ajustes');
        itemSettings.connect('activate', () => spawn([BIN, '--settings']));
        this._indicator.menu.addMenuItem(itemSettings);

        const itemRestart = new PopupMenu.PopupMenuItem('Reiniciar servicio');
        itemRestart.connect('activate', () => {
            spawn(['systemctl', '--user', 'restart', 'openmidea.service']);
        });
        this._indicator.menu.addMenuItem(itemRestart);

        Main.panel.addToStatusArea('openmidea-tray', this._indicator, 0, 'right');

        this._statePath = `${GLib.get_user_runtime_dir()}/openmidea-state.json`;
        this._refreshLabel();
        this._timerId = GLib.timeout_add_seconds(GLib.PRIORITY_DEFAULT, 3, () => {
            this._refreshLabel();
            return GLib.SOURCE_CONTINUE;
        });
    }

    _refreshLabel() {
        try {
            const [ok, bytes] = GLib.file_get_contents(this._statePath);
            if (!ok || !bytes) {
                return;
            }
            const data = JSON.parse(new TextDecoder('utf-8').decode(bytes));
            let next = '--';
            if (data.online !== false) {
                const hasIn = typeof data.indoor_temperature === 'number';
                const hasOut = typeof data.outdoor_temperature === 'number';
                if (hasIn || hasOut) {
                    const ind = hasIn ? `${Math.round(data.indoor_temperature)}°` : '--';
                    const out = hasOut ? `${Math.round(data.outdoor_temperature)}°` : '--';
                    next = `${ind}/${out}`;
                } else if (typeof data.tray_label === 'string') {
                    next = data.tray_label;
                }
                if (typeof data.watts === 'number' && Number.isFinite(data.watts)) {
                    const w = Math.max(0, Math.round(data.watts));
                    next += w >= 1000 ? ` · ${(w / 1000).toFixed(1)}kW` : ` · ${w}W`;
                }
            }
            if (this._label) {
                this._label.set_text(next);
            }
        } catch (_e) {
            if (this._label) {
                this._label.set_text('--');
            }
        }
    }

    disable() {
        if (this._timerId) {
            GLib.source_remove(this._timerId);
            this._timerId = 0;
        }
        this._label = null;
        this._indicator?.destroy();
        this._indicator = null;
    }
}
