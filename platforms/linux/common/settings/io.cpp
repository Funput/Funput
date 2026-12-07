#include "settings/settings.h"

#include <fstream>
#include <sys/stat.h>

#include <nlohmann/json.hpp>

#include "settings/io/names.h"

namespace funput {
namespace {
using json = nlohmann::json;
using namespace names;

// Absent, or anything but a string, is no letter: that is how a file written
// before the key existed spelled, and the Settings app always writes it.
ExtraOnsetLetters parseOnsets(const json &data) {
    const auto value = data.find("extraOnsets");
    if (value == data.end() || !value->is_string()) return {};
    return ExtraOnsetLetters::fromId(value->get<std::string>());
}

// The trace switches are typed by hand, so `1` or `"true"` will happen. `value()`
// would throw on the type, and nothing between here and the inotify callback
// catches, so a near miss would take the engine down. It reads as off instead, which
// also suits every other switch whose absence means off.
bool flag(const json &data, const char *key) {
    const auto value = data.find(key);
    return value != data.end() && value->is_boolean() && value->get<bool>();
}
} // namespace

bool Settings::reloadIfChanged() {
    const std::string file = path();
    if (file.empty()) return false;
    struct stat status {};
    if (::stat(file.c_str(), &status) != 0) return false;
    if (static_cast<int64_t>(status.st_mtime) == lastMtime_) return false;
    return reload();
}

bool Settings::reload() {
    const std::string file = path();
    struct stat status {};
    if (file.empty() || ::stat(file.c_str(), &status) != 0) return false;
    lastMtime_ = static_cast<int64_t>(status.st_mtime);
    std::ifstream input(file);
    if (!input) return false;
    json data = json::parse(input, nullptr, false);
    if (!data.is_object()) return false;
    const Settings previous = *this;
    method = parseMethod(data.value("method", std::string(methodString(method))));
    // A file without this key predates tone-style settings. Keep those users on
    // the placement they already had; only a missing file receives the new default.
    toneStyle = parseTone(data.value("toneStyle", std::string("traditional")));
    enabled = data.value("enabled", enabled);
    smartRestore = data.value("smartRestore", smartRestore);
    eagerRestore = data.value("eagerRestore", eagerRestore);
    spellCheck = data.value("spellCheck", spellCheck);
    autoCapitalize = data.value("autoCapitalize", autoCapitalize);
    extraOnsets = parseOnsets(data);
    bracketVowels = data.value("bracketVowels", bracketVowels);
    shortcutsEnabled = data.value("shortcutsEnabled", shortcutsEnabled);
    shortcutSmartCase = data.value("shortcutSmartCase", shortcutSmartCase);
    shortcutsInEnglish = data.value("shortcutsInEnglish", shortcutsInEnglish);
    shortcutOnEnter = flag(data, "shortcutOnEnter");
    shortcutOnTab = flag(data, "shortcutOnTab");
    toggleHotkey = parseHotkey(data.value("toggleHotkey", std::string(hotkeyString(toggleHotkey))));
    flipHotkey = parseFlip(data.value("flipHotkey", std::string(flipString(flipHotkey))));
    // Absent is off, not "keep the current value": the Settings app rewrites the file
    // without these keys, and that rewrite has to stop a running trace.
    trace = flag(data, "trace");
    traceRaw = flag(data, "traceRaw");
    shortcuts.clear();
    if (const auto items = data.find("shortcuts"); items != data.end() && items->is_array()) {
        for (const auto &item : *items) {
            if (item.is_object() && item.contains("trigger") && item["trigger"].is_string() &&
                item.contains("expansion") && item["expansion"].is_string()) {
                shortcuts.emplace_back(item["trigger"].get<std::string>(),
                                       item["expansion"].get<std::string>());
            }
        }
    }
    return method != previous.method || toneStyle != previous.toneStyle ||
           enabled != previous.enabled || smartRestore != previous.smartRestore ||
           eagerRestore != previous.eagerRestore || spellCheck != previous.spellCheck ||
           autoCapitalize != previous.autoCapitalize || extraOnsets != previous.extraOnsets ||
           bracketVowels != previous.bracketVowels ||
           toggleHotkey != previous.toggleHotkey || flipHotkey != previous.flipHotkey ||
           shortcuts != previous.shortcuts || shortcutsEnabled != previous.shortcutsEnabled ||
           shortcutSmartCase != previous.shortcutSmartCase ||
           shortcutsInEnglish != previous.shortcutsInEnglish ||
           shortcutOnEnter != previous.shortcutOnEnter || shortcutOnTab != previous.shortcutOnTab ||
           trace != previous.trace || traceRaw != previous.traceRaw;
}

bool Settings::sameTyping(const Settings &other) const {
    return method == other.method && toneStyle == other.toneStyle &&
           enabled == other.enabled && smartRestore == other.smartRestore &&
           eagerRestore == other.eagerRestore && spellCheck == other.spellCheck &&
           autoCapitalize == other.autoCapitalize && extraOnsets == other.extraOnsets &&
           bracketVowels == other.bracketVowels;
}

void Settings::save() const {
    const std::string file = path();
    if (file.empty()) return;
    json data = json::object();
    if (std::ifstream input(file); input) {
        json previous = json::parse(input, nullptr, false);
        if (previous.is_object()) data = std::move(previous);
    }
    data["method"] = methodString(method);
    data["toneStyle"] = toneString(toneStyle);
    data["enabled"] = enabled;
    data["smartRestore"] = smartRestore;
    data["eagerRestore"] = eagerRestore;
    data["spellCheck"] = spellCheck;
    data["autoCapitalize"] = autoCapitalize;
    // Not `extraOnsets` or `bracketVowels`: the addon never changes them, so writing
    // its copy back could only undo a choice the Settings app saved since the last
    // reload, or drop a letter a newer build wrote. The merge above keeps both keys.
    // The key that used to switch direct typing off. Nothing reads it any more, and a
    // stale `false` in the file would only suggest that it still does something.
    data.erase("nonPreedit");
    // Nor `trace` / `traceRaw`: they are switched by editing the file, so the file is
    // their only owner. The merge keeps whatever it says; the struct's copy is never
    // written, so a VI/EN toggle can neither start a trace nor stop one. Nor
    // `shortcutOnEnter` / `shortcutOnTab`, which only the Settings app changes.
    data["shortcutsEnabled"] = shortcutsEnabled;
    data["shortcutSmartCase"] = shortcutSmartCase;
    data["shortcutsInEnglish"] = shortcutsInEnglish;
    data["toggleHotkey"] = hotkeyString(toggleHotkey);
    data["flipHotkey"] = flipString(flipHotkey);
    std::ofstream output(file, std::ios::trunc);
    if (output) output << data.dump(2);
}

} // namespace funput
