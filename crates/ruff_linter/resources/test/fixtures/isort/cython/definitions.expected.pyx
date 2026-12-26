import os
import sys  # I001


cdef int answer():
    return 42
from libc.math cimport sqrt  # I001
from libc.stdlib cimport malloc


cdef class Point:
    pass
import time  # I001

cdef int count = 0


cdef int nested_cdef():
    import os
    import sys  # I001
    return 0


cpdef int nested_cpdef():
    import os
    import sys  # I001
    return 0


cdef class Nested:
    cdef int cdef_method(self):
        import os
        import sys  # I001
        return 0
