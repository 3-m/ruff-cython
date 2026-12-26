# PYI041: redundant-numeric-union
# cython : annotation_typing=False, language_level=3, annotation_typing=True

import cython
from cython cimport annotation_typing
cimport cython as cy

# not-applicable(cdef): annotation typing is disabled in this fixture
# not-applicable(cpdef): annotation typing is disabled in this fixture
# not-applicable(cdef class): annotation typing is disabled in this fixture

# The last repeated directive assignment wins.
def module_enabled(value: int | float) -> None: ...

# A function-level opt-in restores Cython's annotation typing.
@cython.annotation_typing(True)
def function_enabled(value: int | float) -> None: ...

# A function-level opt-out keeps the Python annotation semantics.
@cython.annotation_typing(False)
def function_disabled(value: int | float) -> None: ...  # PYI041

@cython.annotation_typing(True)
class Enabled:
    def method(self, value: int | float) -> None: ...

@cython.annotation_typing(False)
class Disabled:
    def method(self, value: int | float) -> None: ...  # PYI041

@annotation_typing(False)
def cimport_disabled(value: int | float) -> None: ...  # PYI041

@cy.annotation_typing(False)
def alias_disabled(value: int | float) -> None: ...  # PYI041

@cy.annotation_typing(True)
class Outer:
    @annotation_typing(False)
    class Inner:
        def method(self, value: int | float) -> None: ...  # PYI041

@annotation_typing
class BareEnabled:
    def method(self, value: int | float) -> None: ...

@cy.annotation_typing
class BareAliasEnabled:
    def method(self, value: int | float) -> None: ...

@cy.annotation_typing(None)
class NoneEnabled:
    def method(self, value: int | float) -> None: ...
