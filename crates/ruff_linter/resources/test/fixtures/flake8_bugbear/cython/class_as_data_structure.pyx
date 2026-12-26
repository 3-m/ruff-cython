# Python case that should fire - class with only __init__
class Point:  # B903
    def __init__(self, x: float, y: float) -> None:
        self.x = x
        self.y = y

# not-applicable(cdef, cpdef): B903 applies to class definitions, not cdef/cpdef function definitions.

# Cython cdef class
# not-applicable(cdef class): extension types can contain C-level fields
cdef class CythonPoint:
    cdef public double x
    cdef public double y
    
    def __init__(self, x: float, y: float) -> None:
        self.x = x
        self.y = y

# Negative case - class with multiple methods shouldn't be reported
class NotADataClass:
    def __init__(self, x: float) -> None:
        self.x = x
    
    def method(self) -> None:
        pass
