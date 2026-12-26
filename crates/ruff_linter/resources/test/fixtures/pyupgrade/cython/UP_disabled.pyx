# The pyupgrade rules that are switched off for Cython. Nothing in this file may be reported:
# each construct is one where the Python rule's premise does not hold in Cython. `docs/cython.md`
# records the reasoning for each.

# UP010: in Cython these are not no-ops. Below the default language level of 2 they are the
# only thing that makes `print` a function and `/` true division, so deleting them changes
# what the rest of the file means, or stops it parsing.
from __future__ import print_function
from __future__ import division
from __future__ import unicode_literals

print('a', 'b', sep='-')


# UP001: Cython honours `__metaclass__` below language level 3, so this is live code rather
# than a Python 2 leftover.
class WithMetaclass:
    __metaclass__ = type


# UP028: Cython can iterate a C array or a C++ container in a `for` loop but cannot
# `yield from` one; it rejects that with "yielding from non-Python object not supported".
# Ruff cannot tell a C iterable from a Python one, so the rewrite is never offered.
cdef int[3] c_array


def walk_c_array():
    for item in c_array:
        yield item


# UP009: a Cython directive comment is not a PEP 263 encoding declaration, even though
# `c_string_encoding` ends in the word the PEP 263 pattern looks for. Deleting the line would
# take `language_level` with it. These are not at the top of the file, where UP009 looks, but
# `UP009_directive_comment.pyx` covers that position.
# cython: c_string_encoding=utf-8


# UP006 and UP007 and UP045: the PEP 585 and PEP 604 rewrites are gated on a Python version
# that says nothing about which syntax Cython accepts, so they stay off.
from typing import List, Optional, Union


def annotated(a: List[int], b: Optional[int], c: Union[int, str]):
    return a, b, c
