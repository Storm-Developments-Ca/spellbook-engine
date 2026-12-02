# This Source Code Form is subject to the terms of the Mozilla Public
# License, v. 2.0. If a copy of the MPL was not distributed with this
# file, You can obtain one at https://mozilla.org/MPL/2.0/.

"""Python glue for spellbook-engine. Every name here is the compiled Rust module's."""

from . import spellbook_engine as _engine
from .spellbook_engine import *  # noqa: F403

__doc__ = _engine.__doc__
__all__ = _engine.__all__
