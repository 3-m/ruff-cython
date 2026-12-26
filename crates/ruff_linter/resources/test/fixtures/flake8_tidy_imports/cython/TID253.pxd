# Test TID253: banned module-level imports (cython pxd)
# not-applicable(cdef, cpdef, cdef class): rule scope "Checks for module-level imports that should instead be imported lazily"

import os  # TID253


