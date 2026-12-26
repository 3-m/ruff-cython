from local cimport Local  # I001

import third_party  # I001

cimport local_defs  # I001

import os  # I001

from libc.stdint cimport uint64_t  # I001
from third_party cimport Thing

import local_module


cdef inline int c_imports():
    import os
    import sys  # I001

    from third_party import thing
    return 0


cpdef inline int cp_imports():
    import os
    import sys  # I001

    from third_party import thing
    return 0


cdef class Holder:
    cdef int value

    cdef inline int method(self):
        import os
        import sys  # I001

        from third_party import thing
        return 0
