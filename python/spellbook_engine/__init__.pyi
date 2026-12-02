# This Source Code Form is subject to the terms of the Mozilla Public
# License, v. 2.0. If a copy of the MPL was not distributed with this
# file, You can obtain one at https://mozilla.org/MPL/2.0/.

"""Type hints for the spellbook_engine module, which is compiled Rust."""

from typing import Literal, final

AttrKind = Literal["pair", "flag", "class", "id"]

@final
class Body:
    @property
    def source(self) -> str: ...
    @property
    def nodes(self) -> list[str | Block]: ...

@final
class Block:
    @property
    def name(self) -> str: ...
    @property
    def line(self) -> int: ...
    @property
    def body(self) -> Body | None: ...
    @property
    def attrs(self) -> list[tuple[AttrKind, str, str | None]]: ...
    def get(self, key: str, default: str | None = None) -> str | None: ...
    def has_flag(self, key: str) -> bool: ...
    def classes(self) -> list[str]: ...
    def id(self) -> str | None: ...

class SpellbookSyntaxError(ValueError):
    kind: str
    line: int
    column: int

def parse(source: str) -> list[str | Block]: ...
