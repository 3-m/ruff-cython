cimport alpha
cimport zeta  # I001

cdef int counter = 0

cimport bravo
cimport yankee  # I001

ctypedef int my_int

import os
import zlib  # I001


cdef void cdef_f():
    import os
    import zlib  # I001
    cdef int local = 0
    import bravo
    import yankee  # I001


cpdef void cpdef_f():
    import os
    import zlib  # I001
    cdef int local = 0
    import bravo
    import yankee  # I001


cdef class Opaque:
    cdef void cdef_method(self):
        import os
        import zlib  # I001
        cdef int local = 0
        import bravo
        import yankee  # I001
