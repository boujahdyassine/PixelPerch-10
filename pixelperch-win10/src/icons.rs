//! Icon font and glyph fallback for Windows 10 ("Segoe MDL2 Assets") vs
//! Windows 11 ("Segoe Fluent Icons"). Prevents missing-glyph tofu boxes on Win10.

/// Maps a Segoe Fluent Icons glyph to a codepoint guaranteed present in
/// Windows 10's built-in "Segoe MDL2 Assets" font.
pub fn win10_glyph(fluent_glyph: char) -> char {
    match fluent_glyph {
        // Media / Playback
        '\u{F8AE}' | '\u{E768}' => '\u{E768}', // Play
        '\u{F8AF}' | '\u{E769}' => '\u{E769}', // Pause
        '\u{F8AC}' | '\u{E892}' => '\u{E892}', // Previous
        '\u{F8AD}' | '\u{E893}' => '\u{E893}', // Next
        // System / Quick Controls
        '\u{E706}' => '\u{E706}', // Brightness
        '\u{E767}' => '\u{E767}', // Volume
        '\u{E701}' => '\u{E701}', // Wi-Fi
        '\u{E702}' => '\u{E702}', // Bluetooth
        '\u{E708}' => '\u{E708}', // Quiet / Night light
        // Navigation / Tabs
        '\u{E710}' => '\u{E710}', // Add
        '\u{E711}' => '\u{E711}', // Cancel / Close
        '\u{E713}' => '\u{E713}', // Settings
        '\u{E718}' => '\u{E718}', // Pin
        '\u{E721}' => '\u{E721}', // Search
        '\u{E72E}' => '\u{E72E}', // Lock
        '\u{E73E}' => '\u{E73E}', // Checkmark
        '\u{E74D}' => '\u{E74D}', // Delete
        '\u{E76B}' => '\u{E76B}', // Back chevron
        '\u{E76C}' => '\u{E76C}', // Forward chevron
        '\u{E77F}' => '\u{E77F}', // Paste / Clipboard
        '\u{E787}' => '\u{E787}', // Calendar
        '\u{E840}' => '\u{E840}', // Pinned
        '\u{E8A5}' => '\u{E8A5}', // Document / Text
        '\u{E8B7}' => '\u{E8B7}', // Folder
        '\u{EA8F}' => '\u{EA8F}', // Bell / Reminder
        '\u{EB9F}' => '\u{EB9F}', // Picture
        // Win11-only Fluent glyphs mapped to safe Win10 MDL2 equivalents:
        '\u{F4A5}' => '\u{E70B}', // Quick Note -> Edit/Note
        '\u{F6FA}' => '\u{E8D6}', // Music Info -> Audio
        other => other,
    }
}

pub fn resolve_glyph(fluent_glyph: char, is_win11: bool) -> char {
    if is_win11 { fluent_glyph } else { win10_glyph(fluent_glyph) }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn maps_win11_only_glyphs_to_mdl2_on_win10() {
        assert_eq!(resolve_glyph('\u{F4A5}', false), '\u{E70B}');
        assert_eq!(resolve_glyph('\u{F4A5}', true), '\u{F4A5}');
        assert_eq!(resolve_glyph('\u{E768}', false), '\u{E768}');
    }
}
