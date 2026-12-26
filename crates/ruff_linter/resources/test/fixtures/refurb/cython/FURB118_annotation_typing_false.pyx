# FURB118: reimplemented-operator
# cython: annotation_typing=False

import cython
from cython cimport annotation_typing
cimport cython as cy

# not-applicable(cdef): annotation typing is disabled in this fixture
# not-applicable(cpdef): annotation typing is disabled in this fixture
# not-applicable(cdef class): annotation typing is disabled in this fixture

# Explicit C declarators remain C types regardless of annotation_typing.
def explicit(int a, b):
    return a * b

# Module-level opt-out leaves this annotation as a Python hint.
def module_disabled(a: cython.int, b):  # FURB118
    return a * b

@annotation_typing(False)
def cimport_disabled(a: cython.int, b):
    return a * b

@cy.annotation_typing(False)
def alias_disabled(a: cython.int, b):
    return a * b

# Variadic parameters remain Python objects, so this is not suppressed by their annotation.
def variadic_args(*args: cython.int):
    return args[0] + args[1]

@cython.annotation_typing(True)
def function_enabled(a: cython.int, b):
    return a * b

@cython.annotation_typing(False)
def function_disabled(a: cython.int, b):
    return a * b

@cython.annotation_typing(True)
class Enabled:
    def method(self, a: cython.int, b):
        return a * b

@cython.annotation_typing(False)
class Disabled:
    def method(self, a: cython.int, b):
        return a * b
