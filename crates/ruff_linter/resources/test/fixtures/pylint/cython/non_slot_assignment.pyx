# PLE0237: non-slot-assignment

# Python baseline (should fire)
class Example:
    __slots__ = ("x",)
    def __init__(self):
        self.y = 1  # PLE0237

# Cython: cdef class with __slots__ and regular def __init__
cdef class CdefExample:
    __slots__ = ("x",)
    def __init__(self):
        self.z = 1  # not-applicable(cdef class): Cython extension types do not support Python `__slots__` semantics

# Cython: cdef class with regular def __init__ (second instance)
cdef class CpdefExample:
    __slots__ = ("x",)
    def __init__(self):
        self.w = 1  # not-applicable(cdef class): Cython extension types do not support Python `__slots__` semantics

# Cython: cdef function - rule doesn't apply to functions
cdef void cdef_func():
    pass  # not-applicable(cdef): rule scope "Checks for assignments to attributes that are not defined in `__slots__`"

# Cython: cpdef function - rule doesn't apply to functions
cpdef object cpdef_func():
    return None  # not-applicable(cpdef): rule scope "Checks for assignments to attributes that are not defined in `__slots__`"

# Negative case - cdef class without slots
cdef class NoSlots:
    def __init__(self):
        self.x = 1

# Negative case - assignment to defined slot
class WithSlots:
    __slots__ = ("x", "y")
    def __init__(self):
        self.x = 1
