//! How much of a document a pane shows, and making it safe to show.

/// How much of a document to put in a pane.
///
/// Panes are for *looking* at, and nobody reads a megabyte in one. The conversion and
/// the warning still run over the whole document — only the display is cut, so a large
/// file cannot make the window crawl while the counts stay honest.
pub(crate) const PREVIEW: usize = 20_000;

/// A document trimmed to what a pane can usefully show, and made safe to show.
///
/// **The control characters are the Linux half of this.** A damaged legacy file
/// decodes into a `String` that may hold `U+0000` or `U+001A`; GTK's `TextBuffer`
/// takes the length rather than stopping at a NUL, so it measures and draws the rest
/// wrongly and Pango complains in the log. Windows never noticed, which is exactly
/// why the sanitising belongs here rather than in one shell.
///
/// A carriage return is **not** one of them. `\r` is a control character, but it is
/// also how every Windows document ends a line, and the whole point of this tool is
/// Windows documents — marking each one would put a `�` at the end of every line of
/// every file it was built for. Line endings are normalised to `\n` instead: GTK and
/// Slint both draw that as one break, where a raw `\r\n` risks two.
///
/// Only the *preview* is sanitised. The conversion and every counter still run over
/// the real text, so nothing this hides can hide a lost character.
pub fn capped(text: &str) -> String {
    let cut = text
        .char_indices()
        .nth(PREVIEW)
        .map_or(text.len(), |(index, _)| index);
    let mut out = String::with_capacity(cut);
    let mut chars = text[..cut].chars().peekable();
    while let Some(c) = chars.next() {
        out.push(match c {
            '\r' => {
                // A lone `\r` still becomes a break rather than vanishing.
                chars.next_if_eq(&'\n');
                '\n'
            }
            '\n' | '\t' => c,
            c if c.is_control() => char::REPLACEMENT_CHARACTER,
            c => c,
        });
    }
    if cut < text.len() {
        out.push('…');
    }
    out
}
