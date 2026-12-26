# A Cython header can end in a keyword or `*` that has no node of its own.
cdef:   pass  # fmt: skip
cdef nogil:   pass  # fmt: skip
cdef public:   pass  # fmt: skip
cdef extern from *:   pass  # fmt: skip
cdef extern from "math.h" nogil:   pass  # fmt: skip
cdef extern from "vector.h" namespace "std" nogil:   pass  # fmt: skip

cdef class Point:   pass  # fmt: skip

cdef  int  clamp(int x) except? -1 nogil:   return x  # fmt: skip

@cython.cfunc
cdef int decorated_clamp(int x):   return x  # fmt: skip

@cython.final
cdef class DecoratedPoint:   pass  # fmt: skip

@decorator_one
# Keep comments between multiple decorators and the definition.
@decorator_two
cdef int multi_decorated_clamp(int x):   return x  # fmt: skip
