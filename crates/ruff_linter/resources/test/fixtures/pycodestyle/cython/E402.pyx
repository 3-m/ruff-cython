# E402: module-import-not-at-top-of-file
# not-applicable(cdef, cpdef, cdef class): E402 only checks module-level imports; imports inside these scopes are not module-level.
"""A module docstring must remain before the import preamble."""

import os
cdef object sys

x = 1

import sys  # E402

cdef object initialized = object()
import pathlib  # E402

cdef class Executable:
    value = 1

import json  # E402
