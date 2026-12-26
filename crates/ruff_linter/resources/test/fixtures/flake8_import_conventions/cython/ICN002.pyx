# ICN002: banned import alias
# Checks for imports with banned aliases (e.g., "import typing as t" is banned)

# Python baseline: should fire (typing as t is banned)
import typing as t  # ICN002

# Python baseline with allowed alias: should NOT fire
import typing as typ

# Banned aliases remain applicable to compile-time imports.
cimport numpy as nmp  # ICN002

# cdef function: should fire for banned alias
cdef int check_cdef():
    import numpy as nmp  # ICN002
    return 1

# cpdef function: should fire for banned alias
cpdef int check_cpdef():
    import typing as ty  # ICN002
    return 1

# cdef class with methods
cdef class MyClass:
    # cdef method: should fire
    cdef int method_cdef(self):
        import numpy as npy  # ICN002
        return 1
    
    # cpdef method: should fire
    cpdef int method_cpdef(self):
        import typing as t  # ICN002
        return 1
    
    # def method: should fire
    def method_def(self):
        import typing as t  # ICN002
        return 1

# Negative case: plain imports are not affected (no alias)
def plain_import():
    import typing
    return typing
