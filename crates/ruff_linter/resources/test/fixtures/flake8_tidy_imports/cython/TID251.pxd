# Test TID251: banned api (cython pxd)

import cython  # TID251

# cdef inline - reported banned import in the function scope
cdef inline void cdef_func():
    import cython.parallel  # TID251

# cpdef inline - reported banned import in the function scope
cpdef inline void cpdef_func():
    import cython.parallel  # TID251

# For cdef class: can't test in .pxd due to Cython syntax limitations
# not-applicable(cdef class): cython error "cimport only allowed at module level"

# Negative case - safe module
import os





