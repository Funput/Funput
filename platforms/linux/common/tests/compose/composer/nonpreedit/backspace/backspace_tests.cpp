// Backspace over committed text in non-preedit: which channel deletes, and when the
// word the caret lands on may be re-opened. Both hinge on whether the document the
// composer reads is current, which is what these cases pin.

#include <doctest/doctest.h>

#include "compose/composer/nonpreedit/appedits/sync.h"
#include "support.h"

using namespace funput;
using namespace funput::test;

// `gox` re-opens, so the second Backspace shortens that word and the app deletes.
// `x` then retones `go` to `gõ`.
TEST_CASE("a re-opened word shortens on the app's Backspace") {
    Composer composer = composerFor(Method::Telex);
    composer.setNonPreedit(true);
    std::string document = typeInSync(composer, "goxx ");
    REQUIRE(document == "gox ");

    const ComposePlan first = composer.onKey(bare(keysym::BackSpace));
    CHECK(first.consumed);
    popChars(document, first.deleteChars);
    CHECK(composer.adoptWordBeforeBackspace()); // `gox` is a word
    composer.observeDocument(document);
    REQUIRE(document == "gox");

    // Inside the re-opened word: the app deletes, the engine only keeps step.
    const ComposePlan second = composer.onKey(bare(keysym::BackSpace));
    CHECK(second.isNoop());
    popChars(document, 1);
    composer.observeDocument(document);
    REQUIRE(document == "go");

    applyPlan(document, composer.onKey(ascii('x')), 'x');
    CHECK(document == "gõ");
}

// Chrome reports surrounding text late, so the reading a Backspace gets can be the
// document from a keystroke ago. After Space the stale copy still reads `gox`: one
// edit confirmed of two, which is not the proof a takeover needs, so the app
// deletes. The word offered comes from the prediction, `gox ` less the space, and
// that word is re-opened; offered from the reading it was `go`, and the next `x`
// wrote `goõ` (retone/scan_tests.cpp). The `x` on `gox` stays a letter.
TEST_CASE("a stale reading of the document is not current enough to take over") {
    Composer composer = composerFor(Method::Telex);
    composer.setNonPreedit(true);

    std::string document;
    std::string reading; // what the client last reported: one keystroke behind
    for (char c : std::string("goxx ")) {
        composer.observeDocument(reading);
        reading = document;
        applyPlan(document, composer.onKey(ascii(c)), c);
    }
    REQUIRE(document == "gox ");

    composer.observeDocument(reading); // still `gox`: the space has not been reported
    REQUIRE(reading == "gox");
    const ComposePlan plan = composer.onKey(bare(keysym::BackSpace));
    CHECK_FALSE(plan.consumed); // no proof the reading is current, so the app deletes
    popChars(document, 1);
    CHECK(composer.adoptWordBeforeBackspace());

    composer.observeDocument(reading);
    applyPlan(document, composer.onKey(ascii('x')), 'x');
    CHECK(document == "goxx");
}
