#include <doctest/doctest.h>

#include "compose/key/boundary.h"

using namespace funput;

TEST_CASE("whitespace ends a word") {
    CHECK(isBoundary(U' '));
    CHECK(isBoundary(U'\t'));
    CHECK(isBoundary(U'\n'));
    CHECK(isBoundary(U'\r'));
}

TEST_CASE("digits are never boundaries") {
    // VNI spells tones with digits, so a digit has to keep reaching the engine.
    for (char32_t c = U'0'; c <= U'9'; ++c) CHECK_FALSE(isBoundary(c));
}

TEST_CASE("letters are never boundaries") {
    for (char32_t c = U'a'; c <= U'z'; ++c) CHECK_FALSE(isBoundary(c));
    for (char32_t c = U'A'; c <= U'Z'; ++c) CHECK_FALSE(isBoundary(c));
}

TEST_CASE("the four ASCII punctuation ranges are boundaries") {
    CHECK(isBoundary(U'!')); // 0x21, start of the first range
    CHECK(isBoundary(U'/')); // 0x2F, end of the first
    CHECK(isBoundary(U':')); // 0x3A
    CHECK(isBoundary(U'@')); // 0x40
    CHECK(isBoundary(U'[')); // 0x5B
    CHECK(isBoundary(U'`')); // 0x60
    CHECK(isBoundary(U'{')); // 0x7B
    CHECK(isBoundary(U'~')); // 0x7E
}

TEST_CASE("brackets end a word in text, whatever the method") {
    // Telex nâng cao spells ơ/ư with [ and ] only while typing, and only when the engine
    // says so: `classify` asks `Handle::composesBracket` (state/brackets_tests.cpp).
    // Text already in the document is just text, and there a bracket ends a word.
    CHECK(isBoundary(U'['));
    CHECK(isBoundary(U']'));
    CHECK(isBoundary(U'\\'));
}

TEST_CASE("non-ASCII is never a boundary") {
    CHECK_FALSE(isBoundary(U'ế'));
    CHECK_FALSE(isBoundary(static_cast<char32_t>(0x0080))); // first past ASCII
    CHECK_FALSE(isBoundary(static_cast<char32_t>(0x00A0))); // no-break space
}

TEST_CASE("isNumpadDigitKeysym matches KP_0..KP_9 and nothing else") {
    CHECK(isNumpadDigitKeysym(0xffb0));       // KP_0
    CHECK(isNumpadDigitKeysym(0xffb9));       // KP_9
    CHECK_FALSE(isNumpadDigitKeysym(0xffaf)); // one below the range
    CHECK_FALSE(isNumpadDigitKeysym(0xffba)); // one above
    CHECK_FALSE(isNumpadDigitKeysym(0x0031)); // the top-row '1', a VNI modifier
}
