# PLC0205 - single-string-slots
# Should fire when __slots__ is a single string

# cdef function: nested class with __slots__ (should fire)
cdef void cdef_func():
    class NestedSlots:
        __slots__ = "name"  # PLC0205

# cpdef function: closures not supported (nested classes not allowed)
# not-applicable(cpdef): cython error "closures inside cpdef functions not yet supported"

# Python cases: single string slots (should fire)
class PersonSingleString:
    __slots__: str = "name"  # PLC0205

    def __init__(self, name: str):
        self.name = name

# Cython cases: single string slots in cdef class
cdef class CythonPersonSingleString:
    cdef public str name
    __slots__ = "name"  # not-applicable(cdef class): Cython extension types do not support Python `__slots__` semantics

    def __init__(self, name):
        self.name = name

# No diagnostic: using tuple
class PersonTuple:
    __slots__: tuple[str, ...] = ("name",)

    def __init__(self, name: str):
        self.name = name

# No diagnostic: using list
class PersonList:
    __slots__ = ["name", "age"]

    def __init__(self, name: str, age: int):
        self.name = name
        self.age = age

# No diagnostic: using multiple strings in tuple
cdef class CythonPersonTuple:
    cdef public str name
    cdef public int age
    __slots__ = ("name", "age")
