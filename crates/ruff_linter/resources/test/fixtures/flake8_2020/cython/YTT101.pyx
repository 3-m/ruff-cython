# YTT101: sys-version-slice3
# Checks for sys.version[:3] which is problematic on Python 3.10+

import sys

# Python baseline - should be flagged
version = sys.version[:3]  # YTT101

# Python negative case - valid alternative
version_info = sys.version_info[:2]  # OK

# Cython cdef function - should be flagged
cdef str cdef_get_version():
    return sys.version[:3]  # YTT101

# Cython cpdef function - should be flagged
cpdef str cpdef_get_version():
    return sys.version[:3]  # YTT101

# Cython cdef class with methods
cdef class CythonClass:
    def regular_method(self):
        return sys.version[:3]  # YTT101
    
    cdef cdef_method(self):
        return sys.version[:3]  # YTT101
    
    cpdef cpdef_method(self):
        return sys.version[:3]  # YTT101
