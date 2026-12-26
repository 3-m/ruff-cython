cimport zeta  # I001
cimport alpha

cdef int counter = 0

cimport yankee  # I001
cimport bravo

ctypedef int my_int

import zlib  # I001
import os


cdef void cdef_f():
    import zlib  # I001
    import os
    cdef int local = 0
    import yankee  # I001
    import bravo


cpdef void cpdef_f():
    import zlib  # I001
    import os
    cdef int local = 0
    import yankee  # I001
    import bravo


cdef class Opaque:
    cdef void cdef_method(self):
        import zlib  # I001
        import os
        cdef int local = 0
        import yankee  # I001
        import bravo
