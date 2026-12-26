from dataclasses import dataclass, InitVar
# not-applicable(cdef): cython error "Cdef functions cannot take arbitrary decorators."
# not-applicable(cpdef): cython error "Cdef functions cannot take arbitrary decorators."

# Python case - should fire
@dataclass
class Foo:
    bar: InitVar[int] = 0

    def __post_init__(self, bar=11):  # RUF033
        pass

# Okay - no default argument
@dataclass
class FooOk:
    bar: InitVar[int] = 0

    def __post_init__(self, bar):
        pass

# Another Python case - should fire
@dataclass
class Foo2:
    bar: InitVar[int] = 0
    baz: InitVar[int] = 1

    def __post_init__(self, bar=11, baz=22):  # RUF033
        pass

# Negative case: non-InitVar but still fires (dataclass + __post_init__ with default)
@dataclass
class Foo3:
    bar: int = 0
    def __post_init__(self, bar=11):  # RUF033
        pass

# Cython context: a dataclass extension type
@dataclass
cdef class CythonClass:
    def __post_init__(self, bar: int = 11):  # RUF033
        pass

# An unannotated parameter gets no fix: `bar: InitVar = 11` crashes the Cython compiler
@dataclass
cdef class CythonClassUnannotated:
    def __post_init__(self, bar=11):  # RUF033
        pass
