// Telex nâng cao's bracket switch ("Gõ [ ra ơ, ] ra ư") reaching the real engine
// through the composer, and the word boundary asking the engine about `[` and `]`
// instead of keeping its own copy of the rule — as Windows and macOS do.

#include <doctest/doctest.h>

#include "settings/support.h"
#include "support.h"

using namespace funput;
using namespace funput::test;

namespace {

Composer composerWith(Method method, bool brackets) {
    Settings settings;
    settings.method = method;
    settings.bracketVowels = brackets;
    settings.shortcuts = {{"vn", "Việt Nam"}};
    Composer composer(settings);
    composer.setNonPreedit(false);
    return composer;
}

} // namespace

TEST_CASE("off, a bracket is punctuation and w still makes ư") {
    Composer on = composerWith(Method::TelexAdvanced, true);
    CHECK(typeDocument(on, "tr[ thw ") == "trơ thư ");
    Composer off = composerWith(Method::TelexAdvanced, false);
    CHECK(typeDocument(off, "tr[ thw ") == "tr[ thư ");
}

// The shells trace and test Backspace with `classify`, so it has to agree with what
// the engine does with the key for every method and both switch positions.
TEST_CASE("a bracket is a boundary unless the engine takes it as a vowel") {
    for (Method method : {Method::Telex, Method::Vni, Method::TelexAdvanced}) {
        for (bool brackets : {true, false}) {
            CAPTURE(static_cast<int>(method));
            CAPTURE(brackets);
            const Composer composer = composerWith(method, brackets);
            const KeyKind expected = method == Method::TelexAdvanced && brackets
                                         ? KeyKind::Compose
                                         : KeyKind::Boundary;
            CHECK(composer.classify(ascii('[')) == expected);
            CHECK(composer.classify(ascii(']')) == expected);
            CHECK(composer.classify(ascii('.')) == KeyKind::Boundary);
            CHECK(composer.classify(ascii('a')) == KeyKind::Compose);
        }
    }
}

// Before the engine was asked, `[` under Telex nâng cao never ended a word, so with the
// switch off it would have reached the engine as a letter and a trigger before it
// would not expand.
TEST_CASE("off, a bracket ends a gõ tắt trigger like any punctuation") {
    Composer composer = composerWith(Method::TelexAdvanced, false);
    type(composer, "vn");
    const ComposePlan plan = composer.onKey(ascii('['));
    CHECK(plan.effect == Effect::Commit);
    CHECK(plan.text == "Việt Nam[");
}

TEST_CASE("a settings change reaches the engine and drops the word") {
    Composer composer = composerWith(Method::TelexAdvanced, true);
    type(composer, "t]");
    REQUIRE(composer.isComposing());
    composer.settings().bracketVowels = false;
    composer.applySettings();
    CHECK_FALSE(composer.isComposing());
    CHECK(composer.classify(ascii('[')) == KeyKind::Boundary);
}

TEST_CASE("the switch reads as on when the file predates it") {
    writeSettingsFile(R"({"method": "telex_advanced"})");
    Settings settings;
    REQUIRE(settings.reload());
    CHECK(settings.bracketVowels);

    writeSettingsFile(R"({"method": "telex_advanced", "bracketVowels": false})");
    CHECK(settings.reload()); // a change, so the composer re-applies
    CHECK_FALSE(settings.bracketVowels);
}

// Owned by the Settings app, like `extraOnsets`: a VI/EN toggle's save must leave the
// key to the merge, or it could undo a choice saved since the last reload.
TEST_CASE("save never writes bracketVowels back over the file's") {
    writeSettingsFile(R"({"method": "telex_advanced", "bracketVowels": true})");
    Settings settings;
    REQUIRE(settings.reload());
    writeSettingsFile(R"({"method": "telex_advanced", "bracketVowels": false})");
    settings.enabled = false;
    settings.save();

    Settings reloaded;
    REQUIRE(reloaded.reload());
    CHECK_FALSE(reloaded.bracketVowels);
    CHECK_FALSE(reloaded.enabled);
}
