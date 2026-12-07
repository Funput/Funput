//! Advanced Telex's bracket vowels: `[` → `ơ` and `]` → `ư`, and the question a
//! host asks before treating either key as punctuation.

use crate::FunputEngine;
use crate::abi;

/// Let Advanced Telex type `ơ` with `[` and `ư` with `]` (`true`, the default), or
/// keep both keys as punctuation that ends the word (`false`). `w` still makes `ư`
/// either way, and Telex and VNI ignore the switch.
///
/// Its own function rather than a `FunputConfig` field, so
/// `funput_configure` leaves it alone. Flipping it while Advanced Telex is selected
/// drops the word being composed, which was typed under the other rule.
///
/// # Safety
/// `engine` must be a valid handle or null.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn funput_set_bracket_vowels(engine: *mut FunputEngine, on: bool) {
    unsafe { abi::with_engine_mut(engine, |e| e.update_config(|c| c.bracket_vowels = on)) }
}

/// Whether the engine takes `codepoint` as an Advanced Telex vowel rather than as
/// punctuation: true only for `[` and `]`, under Advanced Telex, with the switch on.
///
/// A host that decides word boundaries itself asks this for `[` and `]` instead of
/// keeping its own copy of the rule, so it can never hand the engine a bracket the
/// engine reads as the end of the word. A null handle or an invalid `codepoint`
/// yields `false`.
///
/// # Safety
/// `engine` must be a valid handle or null.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn funput_composes_bracket(
    engine: *const FunputEngine,
    codepoint: u32,
) -> bool {
    unsafe {
        abi::with_engine_ref(engine, |e| {
            char::from_u32(codepoint).is_some_and(|key| e.config().composes_bracket(key))
        })
    }
}

#[cfg(test)]
mod tests {
    use crate::*;

    fn composes(engine: *mut FunputEngine, key: char) -> bool {
        unsafe { funput_composes_bracket(engine, key as u32) }
    }

    #[test]
    fn a_null_handle_is_a_no_op() {
        unsafe {
            funput_set_bracket_vowels(std::ptr::null_mut(), false);
            assert!(!funput_composes_bracket(std::ptr::null(), '[' as u32));
        }
    }

    #[test]
    fn only_advanced_telex_with_the_switch_on_composes_brackets() {
        let engine = funput_engine_new();
        for method in [METHOD_TELEX, METHOD_VNI, METHOD_TELEX_ADVANCED] {
            for on in [true, false] {
                unsafe {
                    funput_set_method(engine, method);
                    funput_set_bracket_vowels(engine, on);
                }
                let expected = on && method == METHOD_TELEX_ADVANCED;
                assert_eq!(composes(engine, '['), expected, "{method} {on}");
                assert_eq!(composes(engine, ']'), expected, "{method} {on}");
                assert!(!composes(engine, '.') && !composes(engine, 'a'));
            }
        }
        assert!(!unsafe { funput_composes_bracket(engine, 0xD800) });
        unsafe { funput_engine_free(engine) };
    }

    #[test]
    fn the_switch_survives_configure_and_a_method_change() {
        let engine = funput_engine_new();
        unsafe {
            funput_set_bracket_vowels(engine, false);
            funput_configure(
                engine,
                FunputConfig {
                    method: METHOD_TELEX_ADVANCED,
                    tone_style: 1,
                    smart_restore: true,
                    eager_restore: true,
                    spell_check: false,
                    auto_capitalize: false,
                },
            );
            assert!(!composes(engine, '['));
            funput_set_method(engine, METHOD_VNI);
            funput_set_method(engine, METHOD_TELEX_ADVANCED);
            assert!(!composes(engine, '['));
            funput_engine_free(engine);
        }
    }

    #[test]
    fn flipping_the_switch_drops_the_open_word() {
        let engine = funput_engine_new();
        let mut buffer = [0u32; 8];
        unsafe {
            funput_set_method(engine, METHOD_TELEX_ADVANCED);
            funput_process_char(engine, 't' as u32);
            funput_process_char(engine, ']' as u32);
            assert_eq!(funput_buffer(engine, buffer.as_mut_ptr(), buffer.len()), 2);
            funput_set_bracket_vowels(engine, false);
            assert_eq!(funput_buffer(engine, buffer.as_mut_ptr(), buffer.len()), 0);
            funput_engine_free(engine);
        }
    }
}
