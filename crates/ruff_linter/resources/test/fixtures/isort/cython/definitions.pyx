import sys  # I001
import os
cdef int answer():
    return 42
from libc.math cimport sqrt  # I001
from libc.stdlib cimport malloc
cdef class Point:
    pass
import time  # I001
cdef int count = 0


cdef int nested_cdef():
    import sys  # I001
    import os
    return 0


cpdef int nested_cpdef():
    import sys  # I001
    import os
    return 0


cdef class Nested:
    cdef int cdef_method(self):
        import sys  # I001
        import os
        return 0
