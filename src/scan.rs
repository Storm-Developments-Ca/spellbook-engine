// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

/// Walks a document and finds each `{~` that is not inside a code fence.
pub(crate) struct Scanner<'a> {
    src: &'a str,
    /// Where the next search starts. The parser moves it past each tag it reads.
    pub(crate) pos: usize,
    fence: Option<Fence>,
}

#[derive(Clone, Copy)]
struct Fence {
    mark: u8,
    len: usize,
}

impl<'a> Scanner<'a> {
    pub(crate) fn new(src: &'a str) -> Self {
        Self {
            src,
            pos: 0,
            fence: None,
        }
    }

    /// Offset of the next `{~` outside a fence, leaving `pos` on it.
    pub(crate) fn next_tag(&mut self) -> Option<usize> {
        let bytes = self.src.as_bytes();
        while self.pos < bytes.len() {
            let line_end = bytes[self.pos..]
                .iter()
                .position(|b| *b == b'\n')
                .map_or(bytes.len(), |i| self.pos + i + 1);
            let line = &self.src[self.pos..line_end];
            // A fence marker counts only at the start of a line.
            let at_line_start = self.pos == 0 || bytes[self.pos - 1] == b'\n';
            if at_line_start && self.toggle_fence(line) {
                self.pos = line_end;
                continue;
            }
            if self.fence.is_none() {
                if let Some(i) = line.find("{~") {
                    self.pos += i;
                    return Some(self.pos);
                }
            }
            self.pos = line_end;
        }
        None
    }

    /// True when `line` opened or closed a fence, or is a marker inside one.
    fn toggle_fence(&mut self, line: &str) -> bool {
        let rest = line.trim_start_matches([' ', '\t']);
        let Some(&mark) = rest.as_bytes().first() else {
            return false;
        };
        if mark != b'`' && mark != b'~' {
            return false;
        }
        let len = rest.bytes().take_while(|b| *b == mark).count();
        if len < 3 {
            return false;
        }
        let info = &rest[len..];
        if let Some(open) = self.fence {
            // A closer matches the opener's mark, is at least as long, and stands alone.
            if open.mark == mark && len >= open.len && info.trim().is_empty() {
                self.fence = None;
            }
            return true;
        }
        // A backtick in the info string makes the line inline code, not a fence.
        if mark == b'`' && info.contains('`') {
            return false;
        }
        self.fence = Some(Fence { mark, len });
        true
    }
}
