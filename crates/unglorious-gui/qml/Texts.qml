pragma Singleton
import QtQuick
import Unglorious
import "board.js" as Board
import "legends.js" as Legends

// Language, legends and the names of things.
QtObject {
    readonly property string language: Session.preferences.language === "desktop" ? (Desktop.locale.startsWith("de") ? "de" : "en")
                                                                                   : Session.preferences.language
    readonly property string legends: {
        const chosen = Session.preferences.legends;
        if (chosen !== "desktop") return chosen;
        if (Desktop.locale.startsWith("de")) return "de";
        return /_(GB|IE)$/.test(Desktop.locale) ? "gb" : "us";
    }
    readonly property string letters: legends === "de" ? "qwertz" : "qwerty"

    // Texts that come from the Rust code.
    function known(english: string): string { return qsTranslate("Catalog", english); }

    function legend(id: string): var { return Legends.legend(legends, id); }

    function base(action: var): string {
        if (action.macro) {
            const found = Store.macros.find(m => m.id === action.macro);
            return found ? macroName(found) : qsTr("Macro %1").arg(action.macro);
        }
        // A code without a name, set by another program.
        if (action.name?.startsWith("Key code ")) return qsTr("Key code %1").arg(action.name.slice(9));
        return action.key && Legends.isSign(action.key) ? legend(action.key)[0] : known(action.name);
    }
    function action(action: var): string {
        if (action.title) return known(action.title);
        const names = [[1, qsTr("Ctrl")], [2, qsTr("Shift")], [4, qsTr("Alt")], [8, qsTr("Super")]];
        return names.filter(n => action.held & n[0]).map(n => n[1]).concat(base(action)).join("+");
    }
    // Shorter, for the picture of a key.
    function onCap(action: var): string {
        if (action.id === "disabled") return qsTr("Off");
        const names = [[1, "controlleft"], [2, "shiftleft"], [4, "altleft"], [8, "metaleft"]];
        return names.filter(n => action.held & n[0]).map(n => legend(n[1])[0]).concat(base(action)).join("+");
    }
    function key(index: int): string {
        if (index === Board.SIDES) return known("Side lights");
        const found = Store.keyOf[index];
        if (!found) return "";
        if (found.id === Board.KNOB) return qsTr("Knob, pressed");
        if (Legends.isSign(found.id)) return legend(found.id)[0];
        return found.factory ? known(found.factory.name) : "Fn";
    }
    // Not the number on the keyboard: it can start at 128 and says nothing.
    function macroName(item: var): string { return item.name || qsTr("Macro without a name"); }
    function newMacroName(): string {
        for (let number = 1; ; number++) {
            const name = qsTr("Macro %1").arg(number);
            if (!Store.macros.some(m => m.name === name)) return name;
        }
    }
    function profile(number: int): string { return Store.slot.names?.[number - 1] || qsTr("Profile %1").arg(number); }

    // ----- what is not on the keyboard yet
    function change(item: var): string {
        switch (item.id) {
        case "effect": return qsTr("effect");
        case "colour": return qsTr("colour");
        case "brightness": return qsTr("brightness");
        case "speed": return qsTr("speed");
        case "key-colours": return qsTr("%n key colour(s)", "", item.count);
        case "side-lights": return qsTr("side lights");
        case "key-brightness": return qsTr("brightness of the key colours");
        case "key-colours-shown": return qsTr("key colours on or off");
        case "keys": return qsTr("%n key(s)", "", item.count);
        case "win-lock": return qsTr("Super key lock");
        case "zones": return qsTr("light zones");
        case "latency": return qsTr("input latency");
        case "caps-indicator": return qsTr("Caps Lock light");
        case "macros": return qsTr("%n macro(s)", "", item.count);
        default: return qsTr("the rest of an interrupted write");
        }
    }
    function changes(list: var): string {
        const several = list.length > 1;
        return list.map(slot => {
            const items = slot.items.map(change).join(", ");
            const here = slot.profile === Store.slot.profile && slot.layer === Store.slot.layer;
            if (!slot.profile || here && !several) return items;
            return qsTr("profile %1, layer %2: %3").arg(slot.profile).arg(slot.layer).arg(items);
        }).join("; ");
    }

    function failure(failure: var): string {
        switch (failure.kind) {
        case "busy": return qsTr("Another program uses the keyboard. Close it and try again.");
        case "blocked": return qsTr("Nothing was written: not everything stored on the keyboard is known.");
        case "read": return qsTr("The keyboard could not be read (%1).").arg(failure.reason);
        case "interrupted": return qsTr("Writing was interrupted. Your changes are still here.");
        case "exchanged": return qsTr("The keyboard was connected again. Check the changes and write once more.");
        case "not-stored": return qsTr("The keyboard did not keep %n setting(s). Your changes are still here.", "", Number(failure.reason));
        case "file": return qsTr("The saved settings cannot be read (%1).").arg(failure.reason);
        case "not-saved": return qsTr("The settings cannot be saved on this computer (%1).").arg(failure.reason);
        default: return qsTr("Something went wrong (%1).").arg(failure.reason);
        }
    }
    // Loading and saving files.
    function problem(result: var): string {
        switch (result.error) {
        case "not-a-profile": return qsTr("This is not a profile file (%1).").arg(result.reason);
        case "too-new": return qsTr("This file was made by a newer version of Unglorious.");
        case "invalid": return qsTr("The profile cannot be used (%1).").arg(result.reason);
        case "not-local": return qsTr("This file is not on this computer.");
        default: return qsTr("The file cannot be used (%1).").arg(result.reason);
        }
    }
}
