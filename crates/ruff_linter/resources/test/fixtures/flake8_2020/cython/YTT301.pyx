# YTT301: sys-version0
# Checks for sys.version[0] which is problematic if Python 10+ comes

import sys

# Python baseline - should be flagged
version_major = sys.version[0]  # YTT301

# Python negative case - valid alternative
major = sys.version_info.major  # OK

# Cython cdef function - should be flagged
cdef str cdef_get_major():
    return sys.version[0]  # YTT301

# Cython cpdef function - should be flagged
cpdef str cpdef_get_major():
    return sys.version[0]  # YTT301

# Cython cdef class with methods
cdef class CythonClass:
    def regular_method(self):
        return sys.version[0]  # YTT301
    
    cdef cdef_method(self):
        return sys.version[0]  # YTT301
    
    cpdef cpdef_method(self):
        return sys.version[0]  # YTT301
