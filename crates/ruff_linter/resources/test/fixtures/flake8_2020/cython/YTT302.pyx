import sys
from sys import version

# Python baseline case
version < "3"  # YTT302

# Python baseline case
sys.version < "3"  # YTT302
sys.version <= "3"  # YTT302
sys.version > "3"  # YTT302
sys.version >= "3"  # YTT302

# Cython context: cdef function
cdef str cdef_version_check():
    if sys.version > "3":  # YTT302
        return "python3"
    return "other"

# Cython context: cpdef function
cpdef str cpdef_version_check():
    if sys.version >= "3":  # YTT302
        return "python3"
    return "other"

# Cython context: cdef class with methods
cdef class VersionChecker:
    # cdef method
    cdef str check_version_cdef(self):
        if sys.version < "3":  # YTT302
            return "old"
        return "new"
    
    # cpdef method
    cpdef str check_version_cpdef(self):
        if sys.version <= "3":  # YTT302
            return "old"
        return "new"
    
    # regular def method (Python context)
    def check_version_def(self):
        if sys.version > "3":  # YTT302
            return "python3"
        return "other"

# Negative case: no diagnostic on other patterns
n = 5
if sys.version_info > (3,):
    pass
