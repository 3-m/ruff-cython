# YTT102: sys-version2
# Checks for sys.version[2] which is problematic on Python 3.10+

import sys

# Python baseline - should be flagged
version_char = sys.version[2]  # YTT102

# Python negative case - valid alternative
minor = sys.version_info.minor  # OK

# Cython cdef function - should be flagged
cdef str cdef_get_version_char():
    return sys.version[2]  # YTT102

# Cython cpdef function - should be flagged
cpdef str cpdef_get_version_char():
    return sys.version[2]  # YTT102

# Cython cdef class with methods
cdef class CythonClass:
    def regular_method(self):
        return sys.version[2]  # YTT102
    
    cdef cdef_method(self):
        return sys.version[2]  # YTT102
    
    cpdef cpdef_method(self):
        return sys.version[2]  # YTT102
