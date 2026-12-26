//! Pressing the user's own keys again, for the ones held back while a long expansion
//! was being typed.

use windows::Win32::UI::Input::KeyboardAndMouse::{
    INPUT, KEYBD_EVENT_FLAGS, KEYEVENTF_EXTENDEDKEY, KEYEVENTF_KEYUP, KEYEVENTF_UNICODE,
    VIRTUAL_KEY, VK_PACKET,
};
use windows::Win32::UI::WindowsAndMessaging::{KBDLLHOOKSTRUCT, LLKHF_EXTENDED, LLKHF_UP};

use super::events::{raw_send, tagged};

/// Marks a replayed key. Unlike our own output it goes through the hook as if the user
/// had just pressed it, but it is never held back a second time.
pub const REPLAY_TAG: usize = 0x4655_4E52; // "FUNR"

/// One key press or release, as the hook saw it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct HeldKey {
    vk: VIRTUAL_KEY,
    scan: u16,
    flags: KEYBD_EVENT_FLAGS,
}

impl From<&KBDLLHOOKSTRUCT> for HeldKey {
    fn from(event: &KBDLLHOOKSTRUCT) -> Self {
        let mut flags = KEYBD_EVENT_FLAGS(0);
        if event.flags.contains(LLKHF_EXTENDED) {
            flags |= KEYEVENTF_EXTENDEDKEY;
        }
        if event.flags.contains(LLKHF_UP) {
            flags |= KEYEVENTF_KEYUP;
        }
        let mut vk = VIRTUAL_KEY(event.vkCode as u16);
        // Text from another program (an on-screen keyboard): the scan code is the
        // character, and it is only sent as one without a virtual key.
        if vk == VK_PACKET {
            vk = VIRTUAL_KEY(0);
            flags |= KEYEVENTF_UNICODE;
        }
        Self {
            vk,
            scan: event.scanCode as u16,
            flags,
        }
    }
}

impl HeldKey {
    fn input(self) -> INPUT {
        tagged(self.vk, self.scan, self.flags, REPLAY_TAG)
    }
}

/// Press or release `key` again.
pub fn replay(key: HeldKey) {
    raw_send(&[key.input()]);
}

#[cfg(test)]
mod tests {
    use super::*;
    use windows::Win32::UI::Input::KeyboardAndMouse::{VK_A, VK_LEFT};
    use windows::Win32::UI::WindowsAndMessaging::KBDLLHOOKSTRUCT_FLAGS;

    fn held(vk: VIRTUAL_KEY, scan: u32, flags: KBDLLHOOKSTRUCT_FLAGS) -> HeldKey {
        HeldKey::from(&KBDLLHOOKSTRUCT {
            vkCode: vk.0.into(),
            scanCode: scan,
            flags,
            time: 5,
            dwExtraInfo: 9,
        })
    }

    #[test]
    fn a_key_comes_back_as_it_was() {
        let none = KBDLLHOOKSTRUCT_FLAGS(0);
        assert_eq!(held(VK_A, 0x1E, none).flags, KEYBD_EVENT_FLAGS(0));
        let release = held(VK_LEFT, 0x4B, LLKHF_EXTENDED | LLKHF_UP);
        assert_eq!(release.flags, KEYEVENTF_EXTENDEDKEY | KEYEVENTF_KEYUP);
        assert_eq!((release.vk, release.scan), (VK_LEFT, 0x4B));
    }

    #[test]
    fn text_from_another_program_stays_text() {
        let key = held(VK_PACKET, 'ế' as u32, KBDLLHOOKSTRUCT_FLAGS(0));
        assert_eq!(key.vk, VIRTUAL_KEY(0));
        assert_eq!((key.scan, key.flags), ('ế' as u16, KEYEVENTF_UNICODE));
    }

    #[test]
    fn a_replayed_key_is_not_mistaken_for_our_own_output() {
        let input = held(VK_A, 0x1E, KBDLLHOOKSTRUCT_FLAGS(0)).input();
        let extra = unsafe { input.Anonymous.ki.dwExtraInfo };
        assert_eq!(extra, REPLAY_TAG);
        assert_ne!(extra, crate::shared::shell::INJECT_TAG);
    }
}
