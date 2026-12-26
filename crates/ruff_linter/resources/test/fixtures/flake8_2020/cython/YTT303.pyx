import sys
from sys import version

# Python baseline case
print(sys.version[:1])  # YTT303
print(version[:1])  # YTT303

# Cython context: cdef function
cdef str get_version_cdef():
    return sys.version[:1]  # YTT303

# Cython context: cpdef function
cpdef str get_version_cpdef():
    return sys.version[:1]  # YTT303

# Cython context: cdef class with methods
cdef class VersionExtractor:
    # cdef method
    cdef str extract_cdef(self):
        return sys.version[:1]  # YTT303
    
    # cpdef method
    cpdef str extract_cpdef(self):
        return sys.version[:1]  # YTT303
    
    # regular def method (Python context)
    def extract_def(self):
        return sys.version[:1]  # YTT303

# Negative case: no diagnostic on other patterns
correct_slice = sys.version_info[:2]
single_version = sys.version[:3]  # Different slice, not [:1]
