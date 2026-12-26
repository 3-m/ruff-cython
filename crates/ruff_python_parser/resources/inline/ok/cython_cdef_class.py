# parse_options: {"mode": "cython"}
cdef class Vector:
    cdef double x, y
cdef class Sub(Vector):
    pass
cdef class Named [object PyNamedObject, type PyNamed_Type]:
    pass
cdef public class Exposed(Vector) [object PyExposedObject, type PyExposed_Type]:
    pass
ctypedef class __builtin__.list [object PyListObject, check_size ignore]:
    pass
cdef extern class builtins.Exception as Exc [object PyBaseExceptionObject]
cdef extern class mod.Thing as Thing:
    pass
@decorator
cdef class Decorated:
    pass
cdef class MultipleBases(Vector, Sub):
    pass
cdef class TrailingComma(Vector,):
    pass
cdef class EmptyBases():
    pass
