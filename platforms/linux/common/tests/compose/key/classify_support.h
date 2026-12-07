// `classify` for the cases about the rules themselves rather than an engine state:
// against a fresh engine configured from `settings`, the way the composer holds one.

#ifndef FUNPUT_TESTS_CLASSIFY_SUPPORT_H
#define FUNPUT_TESTS_CLASSIFY_SUPPORT_H

#include "compose/key/classify.h"

namespace funput::test {

inline KeyKind classify(const KeyEvent &ev, const Settings &settings) {
    Handle engine;
    engine.configure(settings);
    return funput::classify(ev, settings, engine);
}

} // namespace funput::test

#endif // FUNPUT_TESTS_CLASSIFY_SUPPORT_H
